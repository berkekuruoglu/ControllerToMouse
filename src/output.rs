use std::collections::HashSet;
use std::mem::size_of;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT,
    SendInput, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_MEDIA_PLAY_PAUSE, VK_RETURN, VK_RIGHT,
    VK_SPACE, VK_TAB, VK_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{WHEEL_DELTA, XBUTTON1, XBUTTON2};

use crate::state::Action;

/// Windows `SendInput` üzerinden fare ve klavye olaylarını güvenle gönderir.
/// Basılı tutulan tüm eylemleri takip eder; duraklatma/çıkış/kopma anında
/// hiçbir tuşun basılı kalmaması için `release_all()` sunar.
#[derive(Default)]
pub struct OutputInjector {
    held_actions: HashSet<Action>,
}

impl OutputInjector {
    pub fn new() -> Self {
        Self::default()
    }

    /// Göreli fare hareketi (piksel).
    pub fn move_mouse(&self, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        send_mouse_input(MOUSEINPUT {
            dx,
            dy,
            mouseData: 0,
            dwFlags: MOUSEEVENTF_MOVE,
            time: 0,
            dwExtraInfo: 0,
        });
    }

    /// Dikey fare tekerleği kaydırması (pozitif = yukarı, negatif = aşağı).
    pub fn scroll_vertical(&self, delta_ticks: i32) {
        if delta_ticks == 0 {
            return;
        }
        send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: (delta_ticks * WHEEL_DELTA as i32) as u32,
            dwFlags: MOUSEEVENTF_WHEEL,
            time: 0,
            dwExtraInfo: 0,
        });
    }

    /// Yatay fare tekerleği kaydırması (pozitif = sağa, negatif = sola).
    pub fn scroll_horizontal(&self, delta_ticks: i32) {
        if delta_ticks == 0 {
            return;
        }
        send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: (delta_ticks * WHEEL_DELTA as i32) as u32,
            dwFlags: MOUSEEVENTF_HWHEEL,
            time: 0,
            dwExtraInfo: 0,
        });
    }

    /// Eylemi basılı duruma geçirir (zaten basılıysa tekrar göndermez).
    pub fn press(&mut self, action: Action) {
        if action == Action::None {
            return;
        }
        if self.held_actions.insert(action) {
            emit_action(action, true);
        }
    }

    /// Tekrarlı klavye tuşu için ek bir basma olayı gönderir (key-repeat).
    pub fn repeat_key(&self, action: Action) {
        if action.supports_repeat() && self.held_actions.contains(&action) {
            emit_action(action, true);
        }
    }

    /// Eylemi serbest bırakır (yalnızca şu an basılıysa bırakma olayı gönderir).
    pub fn release(&mut self, action: Action) {
        if self.held_actions.remove(&action) {
            emit_action(action, false);
        }
    }

    /// Basılı kalmış tüm fare ve klavye eylemlerini güvenli biçimde bırakır.
    pub fn release_all(&mut self) {
        let active: Vec<Action> = self.held_actions.drain().collect();
        for action in active {
            emit_action(action, false);
        }
    }
}

impl Drop for OutputInjector {
    fn drop(&mut self) {
        self.release_all();
    }
}

fn emit_action(action: Action, down: bool) {
    match action {
        Action::None => {}
        Action::MouseLeft => send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: 0,
            dwFlags: if down {
                MOUSEEVENTF_LEFTDOWN
            } else {
                MOUSEEVENTF_LEFTUP
            },
            time: 0,
            dwExtraInfo: 0,
        }),
        Action::MouseRight => send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: 0,
            dwFlags: if down {
                MOUSEEVENTF_RIGHTDOWN
            } else {
                MOUSEEVENTF_RIGHTUP
            },
            time: 0,
            dwExtraInfo: 0,
        }),
        Action::MouseMiddle => send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: 0,
            dwFlags: if down {
                MOUSEEVENTF_MIDDLEDOWN
            } else {
                MOUSEEVENTF_MIDDLEUP
            },
            time: 0,
            dwExtraInfo: 0,
        }),
        Action::MouseBack => send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: XBUTTON1 as u32,
            dwFlags: if down {
                MOUSEEVENTF_XDOWN
            } else {
                MOUSEEVENTF_XUP
            },
            time: 0,
            dwExtraInfo: 0,
        }),
        Action::MouseForward => send_mouse_input(MOUSEINPUT {
            dx: 0,
            dy: 0,
            mouseData: XBUTTON2 as u32,
            dwFlags: if down {
                MOUSEEVENTF_XDOWN
            } else {
                MOUSEEVENTF_XUP
            },
            time: 0,
            dwExtraInfo: 0,
        }),
        Action::KeyEnter => send_key_input(VK_RETURN, false, down),
        Action::KeyEscape => send_key_input(VK_ESCAPE, false, down),
        Action::KeyUp => send_key_input(VK_UP, true, down),
        Action::KeyDown => send_key_input(VK_DOWN, true, down),
        Action::KeyLeft => send_key_input(VK_LEFT, true, down),
        Action::KeyRight => send_key_input(VK_RIGHT, true, down),
        Action::KeyBackspace => send_key_input(VK_BACK, false, down),
        Action::KeyTab => send_key_input(VK_TAB, false, down),
        Action::KeySpace => send_key_input(VK_SPACE, false, down),
        Action::VolumeUp => send_key_input(VK_VOLUME_UP, true, down),
        Action::VolumeDown => send_key_input(VK_VOLUME_DOWN, true, down),
        Action::VolumeMute => send_key_input(VK_VOLUME_MUTE, true, down),
        Action::MediaPlayPause => send_key_input(VK_MEDIA_PLAY_PAUSE, true, down),
    }
}

fn send_mouse_input(mi: MOUSEINPUT) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi },
    };
    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_key_input(vk: u16, extended: bool, down: bool) {
    let mut flags = 0u32;
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if !down {
        flags |= KEYEVENTF_KEYUP;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}
