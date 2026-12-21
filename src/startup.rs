use crate::config::APP_NAME;
use std::env;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, REG_VALUE_TYPE, RegCloseKey,
    RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};

const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn expected_command() -> Option<String> {
    let exe = env::current_exe().ok()?;
    Some(format!("\"{}\" --minimized", exe.display()))
}

pub fn is_enabled() -> bool {
    let Some(expected) = expected_command() else {
        return false;
    };

    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(APP_NAME);
    let mut hkey: HKEY = std::ptr::null_mut();

    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != ERROR_SUCCESS {
        return false;
    }

    let mut value_type: REG_VALUE_TYPE = 0;
    let mut buf_bytes: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null(),
            &mut value_type,
            std::ptr::null_mut(),
            &mut buf_bytes,
        )
    };

    let result = if status == ERROR_SUCCESS && value_type == REG_SZ && buf_bytes >= 2 {
        let mut buf: Vec<u16> = vec![0; (buf_bytes as usize).div_ceil(2)];
        let status = unsafe {
            RegQueryValueExW(
                hkey,
                value_name.as_ptr(),
                std::ptr::null(),
                &mut value_type,
                buf.as_mut_ptr() as *mut u8,
                &mut buf_bytes,
            )
        };
        if status == ERROR_SUCCESS {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let actual = String::from_utf16_lossy(&buf[..end]);
            actual.eq_ignore_ascii_case(&expected)
        } else {
            false
        }
    } else {
        false
    };

    unsafe {
        RegCloseKey(hkey);
    }
    result
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(APP_NAME);
    let mut hkey: HKEY = std::ptr::null_mut();

    let status =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) };
    if status != ERROR_SUCCESS {
        return Err(format!("Không mở được Registry Run key (err={status})"));
    }

    let res = if enable {
        let Some(cmd) = expected_command() else {
            unsafe {
                RegCloseKey(hkey);
            }
            return Err("Không lấy được đường dẫn file thực thi".to_string());
        };
        let wide = to_wide_null(&cmd);
        let byte_len = (wide.len() * std::mem::size_of::<u16>()) as u32;
        let status = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                byte_len,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("Không ghi được Registry Run value (err={status})"))
        }
    } else {
        let status = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
        if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("Không xóa được Registry Run value (err={status})"))
        }
    };

    unsafe {
        RegCloseKey(hkey);
    }
    res
}
