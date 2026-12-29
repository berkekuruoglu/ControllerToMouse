use std::collections::HashMap;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HIDP_BUTTON_CAPS, HIDP_CAPS, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidP_GetButtonCaps,
    HidP_GetCaps, HidP_GetUsageValue, HidP_GetUsages, HidP_GetValueCaps, HidP_Input,
    PHIDP_PREPARSED_DATA,
};
use windows_sys::Win32::Foundation::{HANDLE, HWND};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, HRAWINPUT, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTDEVICELIST, RAWINPUTHEADER, RID_DEVICE_INFO, RID_INPUT,
    RIDEV_DEVNOTIFY, RIDEV_INPUTSINK, RIDI_DEVICEINFO, RIDI_DEVICENAME, RIDI_PREPARSEDDATA,
    RIM_TYPEHID, RegisterRawInputDevices,
};

use crate::state::{Buttons, GamepadState};

const USAGE_PAGE_GENERIC_DESKTOP: u16 = 0x01;
const USAGE_PAGE_BUTTON: u16 = 0x09;
const USAGE_JOYSTICK: u16 = 0x04;
const USAGE_GAMEPAD: u16 = 0x05;

const USAGE_X: u16 = 0x30;
const USAGE_Y: u16 = 0x31;
const USAGE_Z: u16 = 0x32;
const USAGE_RX: u16 = 0x33;
const USAGE_RY: u16 = 0x34;
const USAGE_RZ: u16 = 0x35;
const USAGE_HAT_SWITCH: u16 = 0x39;

const VENDOR_SONY: u32 = 0x054C;
const VENDOR_NINTENDO: u32 = 0x057E;
const UNPARSEABLE_RESET_AFTER: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HidProfile {
    Sony,
    Nintendo,
    Generic,
}

impl HidProfile {
    fn label(self) -> &'static str {
        match self {
            Self::Sony => "Sony (DualSense / DualShock)",
            Self::Nintendo => "Nintendo HID",
            Self::Generic => "Generic USB HID",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidDeviceSummary {
    pub profile: &'static str,
    pub vid: u32,
    pub pid: u32,
}

pub fn enumerate_hid_gamepads() -> Vec<HidDeviceSummary> {
    let mut count = 0u32;
    let elem_size = size_of::<RAWINPUTDEVICELIST>() as u32;
    unsafe {
        if GetRawInputDeviceList(null_mut(), &mut count, elem_size) != 0 || count == 0 {
            return Vec::new();
        }
    }
    let mut list: Vec<RAWINPUTDEVICELIST> = vec![unsafe { std::mem::zeroed() }; count as usize];
    let got = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, elem_size) };
    if got == u32::MAX {
        return Vec::new();
    }

    let mut out = Vec::new();
    for entry in &list[..got as usize] {
        if entry.dwType != RIM_TYPEHID {
            continue;
        }
        if let Some(name) = get_device_name(entry.hDevice)
            && name.to_ascii_uppercase().contains("IG_")
        {
            continue;
        }
        let Some((vid, pid, usage_page, usage)) = get_hid_device_info(entry.hDevice) else {
            continue;
        };
        if usage_page != USAGE_PAGE_GENERIC_DESKTOP
            || (usage != USAGE_GAMEPAD && usage != USAGE_JOYSTICK)
        {
            continue;
        }
        let profile = match vid {
            VENDOR_SONY => HidProfile::Sony,
            VENDOR_NINTENDO => HidProfile::Nintendo,
            _ => HidProfile::Generic,
        };
        out.push(HidDeviceSummary {
            profile: profile.label(),
            vid,
            pid,
        });
    }
    out
}

#[derive(Debug, Clone)]
struct AxisCap {
    usage: u16,
    logical_min: i32,
    logical_max: i32,
    bit_size: u16,
}

struct CachedHidDevice {
    ignored_xinput: bool,
    profile: HidProfile,
    preparsed: Vec<u8>,
    axes: Vec<AxisCap>,
    hat: Option<AxisCap>,
    max_buttons: usize,
}

#[derive(Debug, Clone)]
struct LiveHidEntry {
    state: GamepadState,
    last_report: Instant,
}

#[derive(Clone, Default)]
pub struct RawHidStore {
    inner: Arc<Mutex<HashMap<isize, LiveHidEntry>>>,
}

impl RawHidStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&self, device_handle: isize, state: GamepadState) {
        self.update_at(device_handle, state, Instant::now());
    }

    pub(crate) fn update_at(&self, device_handle: isize, state: GamepadState, now: Instant) {
        if let Ok(mut map) = self.inner.lock() {
            map.insert(
                device_handle,
                LiveHidEntry {
                    state,
                    last_report: now,
                },
            );
        }
    }

    pub(crate) fn handle_unparseable_at(&self, device_handle: isize, now: Instant) {
        if let Ok(mut map) = self.inner.lock()
            && let Some(entry) = map.get_mut(&device_handle)
            && now.duration_since(entry.last_report) >= UNPARSEABLE_RESET_AFTER
        {
            entry.state = GamepadState::default();
        }
    }

    pub fn remove(&self, device_handle: isize) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(&device_handle);
        }
    }

    pub fn snapshot(&self) -> Vec<GamepadState> {
        self.inner
            .lock()
            .map(|map| map.values().map(|e| e.state).collect())
            .unwrap_or_default()
    }
}

pub struct RawHidReceiver {
    cache: HashMap<isize, CachedHidDevice>,
    store: RawHidStore,
}

impl RawHidReceiver {
    pub fn new(store: RawHidStore) -> Self {
        Self {
            cache: HashMap::new(),
            store,
        }
    }

    pub fn register(hwnd: HWND) -> bool {
        let devices = [
            RAWINPUTDEVICE {
                usUsagePage: USAGE_PAGE_GENERIC_DESKTOP,
                usUsage: USAGE_GAMEPAD,
                dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
                hwndTarget: hwnd,
            },
            RAWINPUTDEVICE {
                usUsagePage: USAGE_PAGE_GENERIC_DESKTOP,
                usUsage: USAGE_JOYSTICK,
                dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
                hwndTarget: hwnd,
            },
        ];
        unsafe {
            RegisterRawInputDevices(
                devices.as_ptr(),
                devices.len() as u32,
                size_of::<RAWINPUTDEVICE>() as u32,
            ) != 0
        }
    }

    pub fn handle_device_change(&mut self, wparam: usize, device_handle: HANDLE) {
        const GIDC_REMOVAL: usize = 2;
        let key = device_handle as isize;
        if wparam == GIDC_REMOVAL {
            self.cache.remove(&key);
            self.store.remove(key);
        }
    }

    pub fn handle_wm_input(&mut self, hrawinput: HRAWINPUT) {
        let mut size = 0u32;
        let header_size = size_of::<RAWINPUTHEADER>() as u32;
        unsafe {
            if GetRawInputData(hrawinput, RID_INPUT, null_mut(), &mut size, header_size) != 0
                || size == 0
            {
                return;
            }
        }

        let mut buf = vec![0u8; size as usize];
        let copied = unsafe {
            GetRawInputData(
                hrawinput,
                RID_INPUT,
                buf.as_mut_ptr() as *mut _,
                &mut size,
                header_size,
            )
        };
        if copied == u32::MAX || (copied as usize) < size_of::<RAWINPUTHEADER>() {
            return;
        }

        let raw = unsafe { &*(buf.as_ptr() as *const RAWINPUT) };
        if raw.header.dwType != RIM_TYPEHID {
            return;
        }

        let hdevice = raw.header.hDevice;
        let key = hdevice as isize;

        let cached = self
            .cache
            .entry(key)
            .or_insert_with(|| inspect_hid_device(hdevice));

        if cached.ignored_xinput || cached.preparsed.is_empty() {
            return;
        }

        let hid = unsafe { &raw.data.hid };
        let report_size = hid.dwSizeHid as usize;
        let report_count = hid.dwCount as usize;
        if report_size == 0 || report_count == 0 {
            return;
        }

        let base_ptr = buf.as_ptr() as usize;
        let data_ptr = hid.bRawData.as_ptr() as usize;
        if data_ptr < base_ptr {
            return;
        }
        let offset = data_ptr - base_ptr;
        let needed = offset.saturating_add(report_size.saturating_mul(report_count));
        if needed > buf.len() {
            return;
        }

        let last_start = offset + (report_count - 1) * report_size;
        let report_slice = &buf[last_start..last_start + report_size];
        if let Some(state) = parse_hid_report(cached, report_slice) {
            self.store.update(key, state);
        } else {
            self.store.handle_unparseable_at(key, Instant::now());
        }
    }
}

fn inspect_hid_device(hdevice: HANDLE) -> CachedHidDevice {
    if let Some(name) = get_device_name(hdevice)
        && name.to_ascii_uppercase().contains("IG_")
    {
        return CachedHidDevice {
            ignored_xinput: true,
            profile: HidProfile::Generic,
            preparsed: Vec::new(),
            axes: Vec::new(),
            hat: None,
            max_buttons: 0,
        };
    }

    let profile = get_device_vid_pid(hdevice)
        .map(|(vid, _pid)| match vid {
            VENDOR_SONY => HidProfile::Sony,
            VENDOR_NINTENDO => HidProfile::Nintendo,
            _ => HidProfile::Generic,
        })
        .unwrap_or(HidProfile::Generic);

    let mut preparsed_size = 0u32;
    unsafe {
        GetRawInputDeviceInfoW(
            hdevice,
            RIDI_PREPARSEDDATA,
            null_mut(),
            &mut preparsed_size,
        );
    }
    if preparsed_size == 0 {
        return CachedHidDevice {
            ignored_xinput: false,
            profile,
            preparsed: Vec::new(),
            axes: Vec::new(),
            hat: None,
            max_buttons: 0,
        };
    }

    let mut preparsed = vec![0u8; preparsed_size as usize];
    let got = unsafe {
        GetRawInputDeviceInfoW(
            hdevice,
            RIDI_PREPARSEDDATA,
            preparsed.as_mut_ptr() as *mut _,
            &mut preparsed_size,
        )
    };
    if got == u32::MAX {
        return CachedHidDevice {
            ignored_xinput: false,
            profile,
            preparsed: Vec::new(),
            axes: Vec::new(),
            hat: None,
            max_buttons: 0,
        };
    }

    let pp = preparsed.as_ptr() as PHIDP_PREPARSED_DATA;
    let mut caps: HIDP_CAPS = unsafe { std::mem::zeroed() };
    if unsafe { HidP_GetCaps(pp, &mut caps) } != HIDP_STATUS_SUCCESS {
        return CachedHidDevice {
            ignored_xinput: false,
            profile,
            preparsed: Vec::new(),
            axes: Vec::new(),
            hat: None,
            max_buttons: 0,
        };
    }

    let mut max_buttons = 0usize;
    let mut btn_caps_len = caps.NumberInputButtonCaps;
    if btn_caps_len > 0 {
        let mut btn_caps: Vec<HIDP_BUTTON_CAPS> =
            vec![unsafe { std::mem::zeroed() }; btn_caps_len as usize];
        if unsafe { HidP_GetButtonCaps(HidP_Input, btn_caps.as_mut_ptr(), &mut btn_caps_len, pp) }
            == HIDP_STATUS_SUCCESS
        {
            for bc in &btn_caps[..btn_caps_len as usize] {
                if bc.UsagePage == USAGE_PAGE_BUTTON {
                    if bc.IsRange != 0 {
                        let range = unsafe { bc.Anonymous.Range };
                        max_buttons = max_buttons
                            .max((range.UsageMax.saturating_sub(range.UsageMin) + 1) as usize);
                    } else {
                        max_buttons += 1;
                    }
                }
            }
        }
    }
    max_buttons = max_buttons.clamp(16, 64);

    let mut axes = Vec::new();
    let mut hat = None;
    let mut val_caps_len = caps.NumberInputValueCaps;
    if val_caps_len > 0 {
        let mut val_caps: Vec<HIDP_VALUE_CAPS> =
            vec![unsafe { std::mem::zeroed() }; val_caps_len as usize];
        if unsafe { HidP_GetValueCaps(HidP_Input, val_caps.as_mut_ptr(), &mut val_caps_len, pp) }
            == HIDP_STATUS_SUCCESS
        {
            for vc in &val_caps[..val_caps_len as usize] {
                if vc.UsagePage != USAGE_PAGE_GENERIC_DESKTOP {
                    continue;
                }
                let usage = if vc.IsRange != 0 {
                    unsafe { vc.Anonymous.Range.UsageMin }
                } else {
                    unsafe { vc.Anonymous.NotRange.Usage }
                };
                let (lmin, lmax) = fix_logical_bounds(vc.LogicalMin, vc.LogicalMax, vc.BitSize);
                let cap = AxisCap {
                    usage,
                    logical_min: lmin,
                    logical_max: lmax,
                    bit_size: vc.BitSize,
                };
                if usage == USAGE_HAT_SWITCH {
                    hat = Some(cap);
                } else if matches!(
                    usage,
                    USAGE_X | USAGE_Y | USAGE_Z | USAGE_RX | USAGE_RY | USAGE_RZ
                ) {
                    axes.push(cap);
                }
            }
        }
    }

    CachedHidDevice {
        ignored_xinput: false,
        profile,
        preparsed,
        axes,
        hat,
        max_buttons,
    }
}

fn fix_logical_bounds(lmin: i32, lmax: i32, bit_size: u16) -> (i32, i32) {
    if lmax > lmin {
        return (lmin, lmax);
    }
    let bits = bit_size.clamp(1, 16) as u32;
    let unsigned_max = ((1u32 << bits) - 1) as i32;
    (0, unsigned_max)
}

fn parse_hid_report(dev: &CachedHidDevice, report: &[u8]) -> Option<GamepadState> {
    let pp = dev.preparsed.as_ptr() as PHIDP_PREPARSED_DATA;
    let report_ptr = report.as_ptr() as *mut u8;
    let report_len = report.len() as u32;

    let mut usage_count = dev.max_buttons as u32;
    let mut pressed = vec![0u16; dev.max_buttons];
    let btn_ok = if dev.max_buttons > 0 {
        let btn_status = unsafe {
            HidP_GetUsages(
                HidP_Input,
                USAGE_PAGE_BUTTON,
                0,
                pressed.as_mut_ptr(),
                &mut usage_count,
                pp,
                report_ptr,
                report_len,
            )
        };
        btn_status == HIDP_STATUS_SUCCESS
    } else {
        false
    };
    let pressed_slice: &[u16] = if btn_ok {
        &pressed[..usage_count as usize]
    } else {
        &[]
    };

    let mut hat_ok = false;
    let mut hat_dir: Option<i32> = None;
    if let Some(ref hat_cap) = dev.hat {
        let mut raw_val = 0u32;
        let ok = unsafe {
            HidP_GetUsageValue(
                HidP_Input,
                USAGE_PAGE_GENERIC_DESKTOP,
                0,
                USAGE_HAT_SWITCH,
                &mut raw_val,
                pp,
                report_ptr,
                report_len,
            )
        };
        if ok == HIDP_STATUS_SUCCESS {
            hat_ok = true;
            hat_dir = Some((raw_val as i32) - hat_cap.logical_min);
        }
    }

    let mut axis_vals = [None::<f32>; 6];
    let mut parsed_axes = 0usize;
    for ax in &dev.axes {
        let mut raw_val = 0u32;
        let ok = unsafe {
            HidP_GetUsageValue(
                HidP_Input,
                USAGE_PAGE_GENERIC_DESKTOP,
                0,
                ax.usage,
                &mut raw_val,
                pp,
                report_ptr,
                report_len,
            )
        };
        if ok != HIDP_STATUS_SUCCESS {
            continue;
        }
        let val = if ax.logical_min < 0 {
            sign_extend(raw_val, ax.bit_size)
        } else {
            raw_val as i32
        };
        let span = (ax.logical_max - ax.logical_min).max(1) as f32;
        let norm01 = ((val - ax.logical_min) as f32 / span).clamp(0.0, 1.0);
        let idx = match ax.usage {
            USAGE_X => 0,
            USAGE_Y => 1,
            USAGE_Z => 2,
            USAGE_RX => 3,
            USAGE_RY => 4,
            USAGE_RZ => 5,
            _ => continue,
        };
        axis_vals[idx] = Some(norm01);
        parsed_axes += 1;
    }

    if !report_has_valid_gamepad_data(!dev.axes.is_empty(), parsed_axes, btn_ok, hat_ok) {
        return None;
    }

    Some(assemble_hid_state(dev.profile, pressed_slice, hat_dir, axis_vals))
}

pub(crate) fn report_has_valid_gamepad_data(
    device_has_axes: bool,
    parsed_axes: usize,
    btn_ok: bool,
    hat_ok: bool,
) -> bool {
    if device_has_axes {
        parsed_axes > 0
    } else {
        btn_ok || hat_ok
    }
}

pub(crate) fn assemble_hid_state(
    profile: HidProfile,
    pressed_usages: &[u16],
    hat_dir: Option<i32>,
    axis_vals: [Option<f32>; 6],
) -> GamepadState {
    let mut state = GamepadState::default();
    let mut digital_lt = false;
    let mut digital_rt = false;

    for &u in pressed_usages {
        map_hid_button(profile, u, &mut state.buttons, &mut digital_lt, &mut digital_rt);
    }

    if let Some(v) = hat_dir {
        match v {
            0 => state.buttons.insert(Buttons::DPAD_UP),
            1 => {
                state.buttons.insert(Buttons::DPAD_UP);
                state.buttons.insert(Buttons::DPAD_RIGHT);
            }
            2 => state.buttons.insert(Buttons::DPAD_RIGHT),
            3 => {
                state.buttons.insert(Buttons::DPAD_DOWN);
                state.buttons.insert(Buttons::DPAD_RIGHT);
            }
            4 => state.buttons.insert(Buttons::DPAD_DOWN),
            5 => {
                state.buttons.insert(Buttons::DPAD_DOWN);
                state.buttons.insert(Buttons::DPAD_LEFT);
            }
            6 => state.buttons.insert(Buttons::DPAD_LEFT),
            7 => {
                state.buttons.insert(Buttons::DPAD_UP);
                state.buttons.insert(Buttons::DPAD_LEFT);
            }
            _ => {}
        }
    }

    if let Some(x) = axis_vals[0] {
        state.lx = x * 2.0 - 1.0;
    }
    if let Some(y) = axis_vals[1] {
        state.ly = -(y * 2.0 - 1.0);
    }

    match profile {
        HidProfile::Sony => {
            if let Some(z) = axis_vals[2] {
                state.rx = z * 2.0 - 1.0;
            }
            if let Some(rz) = axis_vals[5] {
                state.ry = -(rz * 2.0 - 1.0);
            }
            state.lt = match axis_vals[3] {
                Some(rx) => rx,
                None if digital_lt => 1.0,
                None => 0.0,
            };
            state.rt = match axis_vals[4] {
                Some(ry) => ry,
                None if digital_rt => 1.0,
                None => 0.0,
            };
        }
        HidProfile::Nintendo | HidProfile::Generic => {
            if let (Some(z), Some(rz)) = (axis_vals[2], axis_vals[5]) {
                state.rx = z * 2.0 - 1.0;
                state.ry = -(rz * 2.0 - 1.0);
            } else if let (Some(rx), Some(ry)) = (axis_vals[3], axis_vals[4]) {
                state.rx = rx * 2.0 - 1.0;
                state.ry = -(ry * 2.0 - 1.0);
            }
            if digital_lt {
                state.lt = 1.0;
            }
            if digital_rt {
                state.rt = 1.0;
            }
        }
    }

    state
}

fn map_hid_button(
    profile: HidProfile,
    usage: u16,
    buttons: &mut Buttons,
    digital_lt: &mut bool,
    digital_rt: &mut bool,
) {
    match profile {
        HidProfile::Sony => match usage {
            1 => buttons.insert(Buttons::WEST),
            2 => buttons.insert(Buttons::SOUTH),
            3 => buttons.insert(Buttons::EAST),
            4 => buttons.insert(Buttons::NORTH),
            5 => buttons.insert(Buttons::LB),
            6 => buttons.insert(Buttons::RB),
            7 => *digital_lt = true,
            8 => *digital_rt = true,
            9 => buttons.insert(Buttons::BACK),
            10 => buttons.insert(Buttons::START),
            11 => buttons.insert(Buttons::L3),
            12 => buttons.insert(Buttons::R3),
            _ => {}
        },
        HidProfile::Nintendo => match usage {
            1 => buttons.insert(Buttons::SOUTH),
            2 => buttons.insert(Buttons::EAST),
            3 => buttons.insert(Buttons::WEST),
            4 => buttons.insert(Buttons::NORTH),
            5 => buttons.insert(Buttons::LB),
            6 => buttons.insert(Buttons::RB),
            7 => *digital_lt = true,
            8 => *digital_rt = true,
            9 => buttons.insert(Buttons::BACK),
            10 => buttons.insert(Buttons::START),
            11 => buttons.insert(Buttons::L3),
            12 => buttons.insert(Buttons::R3),
            _ => {}
        },
        HidProfile::Generic => match usage {
            1 => buttons.insert(Buttons::SOUTH),
            2 => buttons.insert(Buttons::EAST),
            3 => buttons.insert(Buttons::WEST),
            4 => buttons.insert(Buttons::NORTH),
            5 => buttons.insert(Buttons::LB),
            6 => buttons.insert(Buttons::RB),
            7 => buttons.insert(Buttons::BACK),
            8 => buttons.insert(Buttons::START),
            9 => buttons.insert(Buttons::L3),
            10 => buttons.insert(Buttons::R3),
            11 => *digital_lt = true,
            12 => *digital_rt = true,
            _ => {}
        },
    }
}

fn sign_extend(val: u32, bit_size: u16) -> i32 {
    let bits = bit_size.clamp(1, 31) as u32;
    let sign_bit = 1u32 << (bits - 1);
    if (val & sign_bit) != 0 {
        (val | (!0u32 << bits)) as i32
    } else {
        val as i32
    }
}

fn get_device_name(hdevice: HANDLE) -> Option<String> {
    let mut chars = 0u32;
    unsafe {
        GetRawInputDeviceInfoW(hdevice, RIDI_DEVICENAME, null_mut(), &mut chars);
    }
    if chars == 0 {
        return None;
    }
    let mut buf = vec![0u16; chars as usize];
    let res = unsafe {
        GetRawInputDeviceInfoW(hdevice, RIDI_DEVICENAME, buf.as_mut_ptr() as *mut _, &mut chars)
    };
    if res == u32::MAX {
        return None;
    }
    let trimmed_len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..trimmed_len]))
}

fn get_hid_device_info(hdevice: HANDLE) -> Option<(u32, u32, u16, u16)> {
    let mut info: RID_DEVICE_INFO = unsafe { std::mem::zeroed() };
    let mut size = size_of::<RID_DEVICE_INFO>() as u32;
    info.cbSize = size;
    let res = unsafe {
        GetRawInputDeviceInfoW(hdevice, RIDI_DEVICEINFO, &mut info as *mut _ as *mut _, &mut size)
    };
    if res == u32::MAX || info.dwType != RIM_TYPEHID {
        return None;
    }
    let hid = unsafe { info.Anonymous.hid };
    Some((hid.dwVendorId, hid.dwProductId, hid.usUsagePage, hid.usUsage))
}

fn get_device_vid_pid(hdevice: HANDLE) -> Option<(u32, u32)> {
    get_hid_device_info(hdevice).map(|(vid, pid, _, _)| (vid, pid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sony_analog_triggers_are_not_overridden_by_digital_buttons() {
        let axes = [
            Some(0.5),
            Some(0.5),
            Some(0.5),
            Some(0.25),
            Some(0.60),
            Some(0.5),
        ];
        let state = assemble_hid_state(HidProfile::Sony, &[7, 8], None, axes);
        assert!((state.lt - 0.25).abs() < 1e-6, "lt was {}", state.lt);
        assert!((state.rt - 0.60).abs() < 1e-6, "rt was {}", state.rt);
    }

    #[test]
    fn sony_triggers_fall_back_to_digital_when_analog_axes_absent() {
        let axes = [Some(0.5), Some(0.5), Some(0.5), None, None, Some(0.5)];
        let state = assemble_hid_state(HidProfile::Sony, &[7, 8], None, axes);
        assert_eq!(state.lt, 1.0);
        assert_eq!(state.rt, 1.0);
    }

    #[test]
    fn unparseable_auxiliary_hid_report_is_ignored() {
        assert!(!report_has_valid_gamepad_data(true, 0, false, false));
        assert!(!report_has_valid_gamepad_data(true, 0, true, false));
        assert!(report_has_valid_gamepad_data(true, 2, false, false));
        assert!(!report_has_valid_gamepad_data(false, 0, false, false));
        assert!(report_has_valid_gamepad_data(false, 0, true, false));
        assert!(report_has_valid_gamepad_data(false, 0, false, true));
    }

    #[test]
    fn hid_profiles_and_hat_switch_map_correctly() {
        let axes = [Some(1.0), Some(0.0), Some(0.0), None, None, Some(1.0)];
        let sony = assemble_hid_state(HidProfile::Sony, &[2, 5], Some(1), axes);
        assert!(sony.buttons.contains(Buttons::SOUTH));
        assert!(sony.buttons.contains(Buttons::LB));
        assert!(sony.buttons.contains(Buttons::DPAD_UP));
        assert!(sony.buttons.contains(Buttons::DPAD_RIGHT));
        assert!((sony.lx - 1.0).abs() < 1e-6);
        assert!((sony.ly - 1.0).abs() < 1e-6);
        assert!((sony.rx - (-1.0)).abs() < 1e-6);
        assert!((sony.ry - (-1.0)).abs() < 1e-6);

        let nin = assemble_hid_state(HidProfile::Nintendo, &[1, 7], Some(8), axes);
        assert!(nin.buttons.contains(Buttons::SOUTH));
        assert_eq!(nin.lt, 1.0);
        assert!(!nin.buttons.contains(Buttons::DPAD_UP));
    }

    #[test]
    fn fix_logical_bounds_and_sign_extend_work() {
        assert_eq!(fix_logical_bounds(0, -1, 8), (0, 255));
        assert_eq!(fix_logical_bounds(0, -1, 16), (0, 65535));
        assert_eq!(fix_logical_bounds(-128, 127, 8), (-128, 127));
        assert_eq!(sign_extend(0xFF, 8), -1);
        assert_eq!(sign_extend(0x80, 8), -128);
        assert_eq!(sign_extend(0x7F, 8), 127);
    }

    #[test]
    fn unparseable_report_resets_state_only_after_250ms_without_valid_report() {
        let store = RawHidStore::new();
        let t0 = Instant::now();
        let active = GamepadState {
            lx: 0.8,
            buttons: Buttons::SOUTH,
            ..Default::default()
        };
        store.update_at(1, active, t0);
        store.update_at(2, active, t0);

        store.handle_unparseable_at(1, t0 + Duration::from_millis(100));
        let snap1 = store.snapshot();
        assert_eq!(snap1.len(), 2);
        assert!(snap1.iter().all(|s| s.buttons.contains(Buttons::SOUTH) && s.lx > 0.5));

        store.handle_unparseable_at(1, t0 + Duration::from_millis(250));
        let map = store.inner.lock().unwrap();
        let dev1 = map.get(&1).unwrap().state;
        let dev2 = map.get(&2).unwrap().state;
        assert_eq!(dev1.buttons, Buttons::NONE);
        assert_eq!(dev1.lx, 0.0);
        assert!(dev2.buttons.contains(Buttons::SOUTH));
        assert!((dev2.lx - 0.8).abs() < 1e-6);
    }
}
