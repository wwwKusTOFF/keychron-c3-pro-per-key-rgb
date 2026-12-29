//! Запуск вместе с Windows: запись в разделе Run текущего пользователя.

use crate::wide;
use std::io;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "Keychorn";

fn command() -> io::Result<Vec<u16>> {
    let exe = std::env::current_exe()?;
    Ok(wide(&format!("\"{}\" --tray", exe.display())))
}

/// Верно, только если запись указывает именно на эту программу.
pub fn enabled() -> bool {
    let (key, name) = (wide(KEY), wide(NAME));
    let mut value = [0u16; 1024];
    let mut size = size_of_val(&value) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut size,
        )
    };
    code == ERROR_SUCCESS && command().is_ok_and(|c| value[..size as usize / 2] == c[..])
}

pub fn set(on: bool) -> io::Result<()> {
    let (key, name) = (wide(KEY), wide(NAME));
    let code = if on {
        let value = command()?;
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                size_of_val(&value[..]) as u32,
            )
        }
    } else {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) }
    };
    match code {
        ERROR_SUCCESS => Ok(()),
        e => Err(io::Error::from_raw_os_error(e as i32)),
    }
}
