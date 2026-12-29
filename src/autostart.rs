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

/// Uygulamanın Windows başlangıcında otomatik çalışacak şekilde kayıtlı olup olmadığını döner.
pub fn is_enabled() -> bool {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value = to_wide_null(VALUE_NAME);
    let mut hkey: HKEY = null_mut();

    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
            != ERROR_SUCCESS
        {
            return false;
        }
        let status = RegQueryValueExW(
            hkey,
            value.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        RegCloseKey(hkey);
        status == ERROR_SUCCESS
    }
}

/// Windows ile otomatik başlatmayı etkinleştirir veya kaldırır (`HKCU\...\Run`).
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
            let command = format!("\"{}\" --minimized", exe.display());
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
                // 2 = ERROR_FILE_NOT_FOUND
                Ok(())
            } else {
                Err(format!("Registry delete error ({status})"))
            }
        };

        RegCloseKey(hkey);
        result
    }
}

/// Yapılandırma dosyasını Windows'un varsayılan metin düzenleyicisinde açar.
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

/// Verilen URL'yi Windows'un varsayılan tarayıcısında açar.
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
