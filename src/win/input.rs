//! Отправка клавиш и событий мыши.

use std::mem::size_of;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::WHEEL_DELTA;

use crate::config::Action;

/// Метка наших собственных событий, чтобы хук их пропускал.
pub const OWN_EVENT: usize = 0x4D47_5354;

fn mouse(flags: u32, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: data as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OWN_EVENT,
            },
        },
    }
}

fn key(vk: u16, up: bool) -> INPUT {
    let mut flags = if up { KEYEVENTF_KEYUP } else { 0 };
    // Стрелки, Home/End, PageUp/Down, Delete, Win, правый Alt и клавиши
    // браузера — «расширенные».
    if matches!(vk, 0x21..=0x28 | 0x2E | 0x5B | 0xA5..=0xA7) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                // Часть программ смотрит на скан-код, а не только на код клавиши.
                wScan: unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OWN_EVENT,
            },
        },
    }
}

fn send(inputs: &[INPUT]) {
    // Отказ возможен, например, для окна администратора; исправить это нечем.
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
}

pub fn right_click() {
    send(&[
        mouse(MOUSEEVENTF_RIGHTDOWN, 0),
        mouse(MOUSEEVENTF_RIGHTUP, 0),
    ]);
}

pub fn perform(action: &Action) {
    match action {
        Action::Scroll(n) => send(&[mouse(MOUSEEVENTF_WHEEL, n * WHEEL_DELTA as i32)]),
        Action::Keys(keys) => {
            let down = keys.iter().map(|&k| key(k, false));
            let up = keys.iter().rev().map(|&k| key(k, true));
            send(&down.chain(up).collect::<Vec<_>>());
        }
    }
}
