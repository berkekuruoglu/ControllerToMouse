use std::cell::RefCell;
use std::ffi::OsStr;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, CLIP_DEFAULT_PRECIS,
    CreateFontW, CreateSolidBrush, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CALCRECT,
    DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW,
    EndPaint, FF_SWISS, FW_NORMAL, FW_SEMIBOLD, FillRect, GetDC, GetDeviceCaps, InvalidateRect,
    LOGPIXELSX, OUT_DEFAULT_PRECIS, PAINTSTRUCT, ReleaseDC, SelectObject, SetBkMode,
    SetDIBitsToDevice, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_TOPMOST,
    KillTimer, LWA_ALPHA, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SPI_GETWORKAREA,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetLayeredWindowAttributes,
    SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW, TranslateMessage, WM_APP,
    WM_DESTROY, WM_ERASEBKGND, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const OSD_CLASS_NAME: &str = "ControllerToMouse_OsdToast";
const WM_APP_SHOW_OSD: u32 = WM_APP + 10;
const WM_APP_QUIT_OSD: u32 = WM_APP + 11;
const TIMER_ID_ANIM: usize = 1;
const TIMER_INTERVAL_MS: u32 = 16;

const FADE_IN_MS: u64 = 110;
const HOLD_MS: u64 = 1350;
const FADE_OUT_MS: u64 = 260;
const MAX_ALPHA: u8 = 242;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsdKind {
    Active,
    Paused,
    Disconnected,
}

#[derive(Debug, Clone)]
struct OsdPayload {
    kind: OsdKind,
    title: String,
    subtitle: String,
}

struct OsdWindowState {
    payload: OsdPayload,
    shown_at: Option<Instant>,
    visible: bool,
    dpi_scale: f32,
}

thread_local! {
    static OSD_STATE: RefCell<Option<OsdWindowState>> = const { RefCell::new(None) };
    static OSD_PENDING: RefCell<Option<Arc<Mutex<Option<OsdPayload>>>>> = const { RefCell::new(None) };
}

pub struct OsdToast {
    hwnd: isize,
    pending: Arc<Mutex<Option<OsdPayload>>>,
    join: Option<JoinHandle<()>>,
}

impl OsdToast {
    pub fn spawn() -> Self {
        let pending = Arc::new(Mutex::new(None));
        let pending_thread = pending.clone();
        let (tx, rx) = std::sync::mpsc::channel::<isize>();

        let join = thread::spawn(move || {
            let Some(hwnd) = create_osd_window() else {
                let _ = tx.send(0);
                return;
            };
            OSD_PENDING.with(|slot| {
                *slot.borrow_mut() = Some(pending_thread);
            });
            OSD_STATE.with(|slot| {
                *slot.borrow_mut() = Some(OsdWindowState {
                    payload: OsdPayload {
                        kind: OsdKind::Active,
                        title: String::new(),
                        subtitle: "ControllerToMouse".to_string(),
                    },
                    shown_at: None,
                    visible: false,
                    dpi_scale: query_system_dpi_scale(),
                });
            });
            let _ = tx.send(hwnd as isize);

            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                DestroyWindow(hwnd);
            }

            OSD_STATE.with(|slot| {
                *slot.borrow_mut() = None;
            });
            OSD_PENDING.with(|slot| {
                *slot.borrow_mut() = None;
            });
        });

        let hwnd = rx.recv().unwrap_or(0);
        Self {
            hwnd,
            pending,
            join: Some(join),
        }
    }

    pub fn show(&self, kind: OsdKind, title: impl Into<String>) {
        if self.hwnd == 0 {
            return;
        }
        if let Ok(mut guard) = self.pending.lock() {
            *guard = Some(OsdPayload {
                kind,
                title: title.into(),
                subtitle: "ControllerToMouse".to_string(),
            });
        }
        unsafe {
            PostMessageW(self.hwnd as HWND, WM_APP_SHOW_OSD, 0, 0);
        }
    }
}

impl Drop for OsdToast {
    fn drop(&mut self) {
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_APP_QUIT_OSD, 0, 0);
            }
        }
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

pub(crate) fn compute_toast_alpha(elapsed_ms: u64) -> Option<u8> {
    let total = FADE_IN_MS + HOLD_MS + FADE_OUT_MS;
    if elapsed_ms >= total {
        return None;
    }
    if elapsed_ms < FADE_IN_MS {
        let frac = (elapsed_ms as f32 / FADE_IN_MS as f32).clamp(0.0, 1.0);
        return Some((frac * MAX_ALPHA as f32).round() as u8);
    }
    if elapsed_ms < FADE_IN_MS + HOLD_MS {
        return Some(MAX_ALPHA);
    }
    let fade_elapsed = elapsed_ms - FADE_IN_MS - HOLD_MS;
    let frac = 1.0 - (fade_elapsed as f32 / FADE_OUT_MS as f32).clamp(0.0, 1.0);
    Some((frac * MAX_ALPHA as f32).round() as u8)
}

pub(crate) fn render_antialiased_dot_bgra(size: i32, bg_rgb: [u8; 3], fg_rgb: [u8; 3]) -> Vec<u8> {
    let dim = size.max(1) as usize;
    let mut pixels = vec![0u8; dim * dim * 4];
    let center = dim as f32 * 0.5;
    let radius = (dim as f32 * 0.5) - 0.5;
    const SS: usize = 4;
    let inv_samples = 1.0 / (SS * SS) as f32;

    for y in 0..dim {
        for x in 0..dim {
            let mut inside = 0usize;
            for sy in 0..SS {
                let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                let dy = py - center;
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let dx = px - center;
                    if dx * dx + dy * dy <= radius * radius {
                        inside += 1;
                    }
                }
            }
            let cov = inside as f32 * inv_samples;
            let inv = 1.0 - cov;
            let r = (bg_rgb[0] as f32 * inv + fg_rgb[0] as f32 * cov).round() as u8;
            let g = (bg_rgb[1] as f32 * inv + fg_rgb[1] as f32 * cov).round() as u8;
            let b = (bg_rgb[2] as f32 * inv + fg_rgb[2] as f32 * cov).round() as u8;
            let idx = (y * dim + x) * 4;
            pixels[idx] = b;
            pixels[idx + 1] = g;
            pixels[idx + 2] = r;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn colorref(rgb: [u8; 3]) -> u32 {
    (rgb[0] as u32) | ((rgb[1] as u32) << 8) | ((rgb[2] as u32) << 16)
}

fn query_system_dpi_scale() -> f32 {
    unsafe {
        let hdc = GetDC(null_mut());
        if hdc.is_null() {
            return 1.0;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSX as i32);
        ReleaseDC(null_mut(), hdc);
        if dpi > 0 {
            (dpi as f32 / 96.0).clamp(1.0, 3.0)
        } else {
            1.0
        }
    }
}

fn query_work_area() -> RECT {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect as *mut _ as *mut _, 0);
    }
    rect
}

fn create_osd_window() -> Option<HWND> {
    let class_name = to_wide_null(OSD_CLASS_NAME);
    unsafe {
        let hinstance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(osd_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let ex_style = WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | WS_EX_TRANSPARENT
            | WS_EX_LAYERED;
        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            class_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            286,
            58,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if hwnd.is_null() {
            return None;
        }

        let dark: u32 = 1;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            size_of::<u32>() as u32,
        );
        let round: u32 = DWMWCP_ROUND as u32;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const _ as *const _,
            size_of::<u32>() as u32,
        );
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
        Some(hwnd)
    }
}

fn measure_title_width(title: &str, dpi_scale: f32) -> i32 {
    let s = |v: f32| (v * dpi_scale).round() as i32;
    let face = to_wide_null("Segoe UI");
    let mut title_w = to_wide_null(title);
    let title_len = title_w.len().saturating_sub(1) as i32;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        let hdc = GetDC(null_mut());
        if hdc.is_null() {
            return 0;
        }
        let font = CreateFontW(
            -s(15.0),
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            face.as_ptr(),
        );
        let old = SelectObject(hdc, font as *mut _);
        DrawTextW(
            hdc,
            title_w.as_mut_ptr(),
            title_len,
            &mut rect,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        DeleteObject(font as *mut _);
        ReleaseDC(null_mut(), hdc);
    }
    rect.right - rect.left
}

fn position_and_show_osd(hwnd: HWND, payload: &OsdPayload, dpi_scale: f32) {
    let min_w = (248.0 * dpi_scale).round() as i32;
    let max_w = (360.0 * dpi_scale).round() as i32;
    let pad_w = (56.0 * dpi_scale).round() as i32;
    let measured = measure_title_width(&payload.title, dpi_scale) + pad_w;
    let w = measured.clamp(min_w, max_w);
    let h = (58.0 * dpi_scale).round() as i32;
    let margin = (20.0 * dpi_scale).round() as i32;
    let work = query_work_area();
    let x = work.right - w - margin;
    let y = work.bottom - h - margin;

    let border_rgb = match payload.kind {
        OsdKind::Active => [0x36, 0x7A, 0x5E],
        OsdKind::Paused => [0x47, 0x4F, 0x62],
        OsdKind::Disconnected => [0x6D, 0x34, 0x37],
    };
    let border_color = colorref(border_rgb);

    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border_color as *const _ as *const _,
            size_of::<u32>() as u32,
        );
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        InvalidateRect(hwnd, null(), 0);
        SetTimer(hwnd, TIMER_ID_ANIM, TIMER_INTERVAL_MS, None);
    }
}

fn paint_osd(hwnd: HWND, state: &OsdWindowState) {
    let scale = state.dpi_scale;
    let s = |v: f32| (v * scale).round() as i32;

    let (bg_rgb, dot_rgb, title_rgb, sub_rgb) = match state.payload.kind {
        OsdKind::Active => (
            [0x16, 0x26, 0x20],
            [0x5B, 0xD6, 0xA2],
            [0xF2, 0xF4, 0xF8],
            [0xA4, 0xB8, 0xAF],
        ),
        OsdKind::Paused => (
            [0x1C, 0x1F, 0x27],
            [0x98, 0xA2, 0xB5],
            [0xF2, 0xF4, 0xF8],
            [0x98, 0xA2, 0xB5],
        ),
        OsdKind::Disconnected => (
            [0x28, 0x1A, 0x1D],
            [0xFF, 0x7A, 0x6E],
            [0xF2, 0xF4, 0xF8],
            [0xC2, 0xA3, 0xA6],
        ),
    };

    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);
        if hdc.is_null() {
            return;
        }

        let bg_brush = CreateSolidBrush(colorref(bg_rgb));
        FillRect(hdc, &ps.rcPaint, bg_brush);
        DeleteObject(bg_brush as *mut _);

        let dot_d = s(12.0).max(8);
        let dot_x = s(17.0);
        let dot_y = ((ps.rcPaint.bottom - ps.rcPaint.top) - dot_d) / 2;
        let dot_pixels = render_antialiased_dot_bgra(dot_d, bg_rgb, dot_rgb);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dot_d,
                biHeight: -dot_d,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [std::mem::zeroed()],
        };
        SetDIBitsToDevice(
            hdc,
            dot_x,
            dot_y,
            dot_d as u32,
            dot_d as u32,
            0,
            0,
            0,
            dot_d as u32,
            dot_pixels.as_ptr() as *const _,
            &bmi,
            DIB_RGB_COLORS,
        );

        SetBkMode(hdc, TRANSPARENT as i32);
        let face = to_wide_null("Segoe UI");

        let title_font = CreateFontW(
            -s(15.0),
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            face.as_ptr(),
        );
        let old_font = SelectObject(hdc, title_font as *mut _);
        SetTextColor(hdc, colorref(title_rgb));
        let mut title_rect = RECT {
            left: s(38.0),
            top: s(9.0),
            right: ps.rcPaint.right - s(14.0),
            bottom: s(31.0),
        };
        let mut title_w = to_wide_null(&state.payload.title);
        let title_len = title_w.len().saturating_sub(1) as i32;
        DrawTextW(
            hdc,
            title_w.as_mut_ptr(),
            title_len,
            &mut title_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
        );

        let sub_font = CreateFontW(
            -s(11.5),
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            face.as_ptr(),
        );
        SelectObject(hdc, sub_font as *mut _);
        SetTextColor(hdc, colorref(sub_rgb));
        let mut sub_rect = RECT {
            left: s(38.0),
            top: s(31.0),
            right: ps.rcPaint.right - s(14.0),
            bottom: s(48.0),
        };
        let mut sub_w = to_wide_null(&state.payload.subtitle);
        let sub_len = sub_w.len().saturating_sub(1) as i32;
        DrawTextW(
            hdc,
            sub_w.as_mut_ptr(),
            sub_len,
            &mut sub_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        SelectObject(hdc, old_font);
        DeleteObject(title_font as *mut _);
        DeleteObject(sub_font as *mut _);
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_APP_SHOW_OSD => {
            let next_payload = OSD_PENDING.with(|slot| {
                slot.borrow()
                    .as_ref()
                    .and_then(|m| m.lock().ok())
                    .and_then(|mut g| g.take())
            });
            if let Some(payload) = next_payload {
                OSD_STATE.with(|slot| {
                    if let Some(state) = slot.borrow_mut().as_mut() {
                        state.dpi_scale = query_system_dpi_scale();
                        state.payload = payload;
                        state.shown_at = Some(Instant::now());
                        state.visible = true;
                        let scale = state.dpi_scale;
                        unsafe {
                            SetLayeredWindowAttributes(hwnd, 0, 24, LWA_ALPHA);
                        }
                        position_and_show_osd(hwnd, &state.payload, scale);
                    }
                });
            }
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ID_ANIM {
                OSD_STATE.with(|slot| {
                    if let Some(state) = slot.borrow_mut().as_mut() {
                        if let Some(shown_at) = state.shown_at {
                            let elapsed = shown_at.elapsed().as_millis() as u64;
                            match compute_toast_alpha(elapsed) {
                                Some(alpha) => unsafe {
                                    SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
                                },
                                None => {
                                    state.shown_at = None;
                                    state.visible = false;
                                    unsafe {
                                        KillTimer(hwnd, TIMER_ID_ANIM);
                                        ShowWindow(hwnd, SW_HIDE);
                                    }
                                }
                            }
                        } else {
                            unsafe {
                                KillTimer(hwnd, TIMER_ID_ANIM);
                            }
                        }
                    }
                });
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            OSD_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    paint_osd(hwnd, state);
                }
            });
            0
        }
        WM_APP_QUIT_OSD => {
            unsafe {
                KillTimer(hwnd, TIMER_ID_ANIM);
                PostQuitMessage(0);
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                KillTimer(hwnd, TIMER_ID_ANIM);
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osd_alpha_curve_fades_in_holds_and_fades_out() {
        assert_eq!(compute_toast_alpha(0), Some(0));
        let mid_in = compute_toast_alpha(FADE_IN_MS / 2).unwrap();
        assert!(mid_in > 0 && mid_in < MAX_ALPHA);
        assert_eq!(compute_toast_alpha(FADE_IN_MS), Some(MAX_ALPHA));
        assert_eq!(compute_toast_alpha(FADE_IN_MS + HOLD_MS - 1), Some(MAX_ALPHA));
        let mid_out = compute_toast_alpha(FADE_IN_MS + HOLD_MS + FADE_OUT_MS / 2).unwrap();
        assert!(mid_out > 0 && mid_out < MAX_ALPHA);
        assert_eq!(compute_toast_alpha(FADE_IN_MS + HOLD_MS + FADE_OUT_MS), None);
    }

    #[test]
    fn antialiased_dot_has_smooth_edge_transition() {
        let bg = [0x16, 0x26, 0x20];
        let fg = [0x5B, 0xD6, 0xA2];
        let pixels = render_antialiased_dot_bgra(12, bg, fg);
        assert_eq!(pixels.len(), 12 * 12 * 4);
        assert_eq!(&pixels[0..3], &[bg[2], bg[1], bg[0]]);
        let center_idx = (6 * 12 + 6) * 4;
        assert_eq!(&pixels[center_idx..center_idx + 3], &[fg[2], fg[1], fg[0]]);
        let has_blended = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|px| px[1] > bg[1] && px[1] < fg[1]);
        assert!(has_blended);
    }
}
