//! Значок возле часов и его меню.

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::{
    APP_NAME, FULLSCREEN_PAUSE, ICON_ID, MSG_TRAY, config_path, load_config, message_box, registry,
    tr, wide,
};

const CMD_FULLSCREEN: usize = 1;
const CMD_AUTOSTART: usize = 2;
const CMD_OPEN: usize = 3;
const CMD_RELOAD: usize = 4;
const CMD_EXIT: usize = 5;

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data
}

/// Значок из ресурсов exe в размере области уведомлений.
fn load_icon() -> HICON {
    unsafe {
        let icon = LoadImageW(
            GetModuleHandleW(null()),
            ICON_ID as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        );
        if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        }
    }
}

pub fn add(hwnd: HWND) {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = MSG_TRAY;
    data.hIcon = load_icon();
    for (to, from) in data.szTip.iter_mut().zip(wide(APP_NAME)) {
        *to = from;
    }
    // Если панель задач ещё не готова, значок добавится по TaskbarCreated.
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
}

pub fn remove(hwnd: HWND) {
    unsafe { Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd)) };
}

pub fn show_menu(hwnd: HWND) {
    let checked = |on: bool| if on { MF_CHECKED } else { MF_UNCHECKED };
    let command = unsafe {
        let menu = CreatePopupMenu();
        let item = |flags: u32, id: usize, text: &str| {
            AppendMenuW(menu, flags, id, wide(text).as_ptr());
        };
        item(
            MF_STRING | checked(FULLSCREEN_PAUSE.get()),
            CMD_FULLSCREEN,
            tr("Пауза в полноэкранном режиме", "Pause in full screen"),
        );
        item(
            MF_STRING | checked(registry::autostart()),
            CMD_AUTOSTART,
            tr("Запускать вместе с Windows", "Start with Windows"),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        item(
            MF_STRING,
            CMD_OPEN,
            tr("Открыть настройки", "Open settings"),
        );
        item(
            MF_STRING,
            CMD_RELOAD,
            tr("Перечитать настройки", "Reload settings"),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        item(MF_STRING, CMD_EXIT, tr("Выход", "Exit"));

        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        // Без этого меню не закрывается щелчком мимо него.
        SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        command as usize
    };

    match command {
        CMD_FULLSCREEN => {
            let on = !FULLSCREEN_PAUSE.get();
            FULLSCREEN_PAUSE.set(on);
            if !registry::set_fullscreen_pause(on) {
                message_box(tr(
                    "Не удалось сохранить настройку.",
                    "Cannot save the setting.",
                ));
            }
        }
        CMD_AUTOSTART => {
            if !registry::set_autostart(!registry::autostart()) {
                message_box(tr(
                    "Не удалось изменить автозапуск.",
                    "Cannot change autostart.",
                ));
            }
        }
        CMD_OPEN => open_settings(),
        CMD_RELOAD => {
            if let Err(e) = load_config() {
                let what = tr("Оставлены прежние настройки", "Previous settings are kept");
                message_box(&format!("{what}: {e}"));
            }
        }
        CMD_EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        _ => {}
    }
}

fn open_settings() {
    let Ok(path) = config_path() else {
        return;
    };
    let arguments = wide(&format!("\"{}\"", path.display()));
    let (verb, editor) = (wide("open"), wide("notepad.exe"));
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            editor.as_ptr(),
            arguments.as_ptr(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}
