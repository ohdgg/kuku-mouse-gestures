//! Автозапуск и переключатели в реестре текущего пользователя.

use std::mem::size_of;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

use super::wide;

const APP: &str = "Software\\KukuMouseGestures";
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "KukuMouseGestures";
const FULLSCREEN: &str = "FullscreenPause";

fn read_number(name: &str) -> Option<u32> {
    let (key, name) = (wide(APP), wide(name));
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(value)
}

fn write_number(name: &str, value: u32) -> bool {
    let (key, name) = (wide(APP), wide(name));
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_DWORD,
            (&raw const value).cast(),
            size_of::<u32>() as u32,
        ) == ERROR_SUCCESS
    }
}

/// Включена по умолчанию.
pub fn fullscreen_pause() -> bool {
    read_number(FULLSCREEN) != Some(0)
}

pub fn set_fullscreen_pause(on: bool) -> bool {
    write_number(FULLSCREEN, on as u32)
}

pub fn autostart() -> bool {
    let (key, name) = (wide(RUN), wide(NAME));
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == ERROR_SUCCESS
    }
}

pub fn set_autostart(on: bool) -> bool {
    let (key, name) = (wide(RUN), wide(NAME));
    if !on {
        return unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) == ERROR_SUCCESS
        };
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let command = wide(&format!("\"{}\"", exe.display()));
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            command.as_ptr().cast(),
            (command.len() * 2) as u32,
        ) == ERROR_SUCCESS
    }
}

/// Автозапуск по умолчанию выключен. Если пользователь его включил,
/// обновляет путь на случай переноса программы.
pub fn refresh_autostart() {
    if autostart() {
        set_autostart(true);
    }
}
