use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "ControllerToMouse";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn expected_command(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

pub fn command_matches_exe(reg_value: &str, exe: &Path) -> bool {
    let trimmed = reg_value.trim();
    if trimmed.is_empty() {
        return false;
    }
    let stored_exe = if let Some(rest) = trimmed.strip_prefix('"') {
        match rest.find('"') {
            Some(end) => &rest[..end],
            None => return false,
        }
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    stored_exe.eq_ignore_ascii_case(&exe.to_string_lossy())
}

pub fn is_enabled() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(reg_value) = read_registered_command() else {
        return false;
    };
    command_matches_exe(&reg_value, &exe)
}

fn read_registered_command() -> Option<String> {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value = to_wide_null(VALUE_NAME);
    let mut hkey: HKEY = null_mut();

    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
            != ERROR_SUCCESS
        {
            return None;
        }
        let mut reg_type = 0u32;
        let mut byte_len = 0u32;
        let status = RegQueryValueExW(
            hkey,
            value.as_ptr(),
            null_mut(),
            &mut reg_type,
            null_mut(),
            &mut byte_len,
        );
        if status != ERROR_SUCCESS || reg_type != REG_SZ || byte_len < 2 {
            RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
        let status2 = RegQueryValueExW(
            hkey,
            value.as_ptr(),
            null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        );
        RegCloseKey(hkey);
        if status2 != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value = to_wide_null(VALUE_NAME);
    let mut hkey: HKEY = null_mut();

    unsafe {
        let open_status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if open_status != ERROR_SUCCESS {
            return Err(format!("Registry key open error ({open_status})"));
        }

        let result = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Executable path unavailable ({e})"))?;
            let command = expected_command(&exe);
            let data = to_wide_null(&command);
            let byte_len = (data.len() * std::mem::size_of::<u16>()) as u32;
            let status = RegSetValueExW(
                hkey,
                value.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                byte_len,
            );
            if status == ERROR_SUCCESS {
                Ok(())
            } else {
                Err(format!("Registry write error ({status})"))
            }
        } else {
            let status = RegDeleteValueW(hkey, value.as_ptr());
            if status == ERROR_SUCCESS || status == 2 {
                Ok(())
            } else {
                Err(format!("Registry delete error ({status})"))
            }
        };

        RegCloseKey(hkey);
        result
    }
}

pub fn open_file_in_editor(path: &Path) {
    let verb = to_wide_null("open");
    let target = to_wide_null(&path.to_string_lossy());
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn open_url(url: &str) {
    let verb = to_wide_null("open");
    let target = to_wide_null(url);
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_matches_exe_detects_moved_binary_and_case() {
        let current = Path::new(r"C:\Users\Alice\Desktop\ControllerToMouse.exe");
        let exact = expected_command(current);
        assert!(command_matches_exe(&exact, current));

        let lower = "\"c:\\users\\alice\\desktop\\controllertomouse.exe\" --minimized";
        assert!(command_matches_exe(lower, current));

        let moved = "\"C:\\Users\\Alice\\Downloads\\ControllerToMouse.exe\" --minimized";
        assert!(!command_matches_exe(moved, current));

        assert!(!command_matches_exe("", current));
        assert!(!command_matches_exe("\"unterminated", current));
    }
}
