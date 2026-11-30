//! Запуск программы, перехват мыши и главное (скрытое) окно.

mod input;
mod registry;
mod target;
mod trail;
mod tray;

use std::cell::{Cell, RefCell};
use std::mem::zeroed;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::config::{self, Config};
use crate::gesture::Recognizer;
use crate::lang::Lang;

const APP_NAME: &str = "Kuku Mouse Gestures";
/// Номер значка в assets/app.rc.
const ICON_ID: usize = 1;

const MSG_START: u32 = WM_APP + 1;
const MSG_MOVE: u32 = WM_APP + 2;
const MSG_FINISH: u32 = WM_APP + 3;
const MSG_TRAY: u32 = WM_APP + 4;

/// Если мышь не двигается дольше, рисование отменяется
/// (например, отпускание кнопки «потерялось» на экране UAC).
const IDLE_TIMER: usize = 1;
const IDLE_MS: u32 = 5000;

thread_local! {
    // Всё работает в одном потоке: хук вызывается там же, где установлен.
    // Заимствования держатся коротко и не пересекают вызовы Windows API.
    static CONFIG: RefCell<Config> = RefCell::new(Config::default());
    /// Идущее сейчас рисование.
    static ACTIVE: RefCell<Option<Recognizer>> = const { RefCell::new(None) };
    static MAIN: Cell<HWND> = const { Cell::new(null_mut()) };
    static FULLSCREEN_PAUSE: Cell<bool> = const { Cell::new(true) };
    /// Сообщение «панель задач создана заново» (после перезапуска проводника).
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Язык интерфейса — по языку Windows.
fn lang() -> Lang {
    Lang::from_langid(unsafe { GetUserDefaultUILanguage() })
}

fn tr(ru: &'static str, en: &'static str) -> &'static str {
    lang().pick(ru, en)
}

/// Строка UTF-16 с нулём на конце.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn message_box(text: &str) {
    let (text, title) = (wide(text), wide(APP_NAME));
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONWARNING,
        )
    };
}

/// gestures.txt лежит рядом с программой.
fn config_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(exe.with_file_name("gestures.txt"))
}

/// Читает настройки; при первом запуске создаёт файл.
/// При ошибке прежние настройки остаются.
fn load_config() -> Result<(), String> {
    let path = config_path()?;
    if !path.exists() {
        // Окончания строк Windows — для старых версий Блокнота.
        let text = config::default_text(lang())
            .replace("\r\n", "\n")
            .replace('\n', "\r\n");
        std::fs::write(&path, text).map_err(|e| {
            let what = tr(
                "не удалось создать gestures.txt",
                "cannot create gestures.txt",
            );
            format!("{what}: {e}")
        })?;
    }
    let text = std::fs::read_to_string(&path).map_err(|e| {
        let what = tr(
            "не удалось прочитать gestures.txt (нужна кодировка UTF-8)",
            "cannot read gestures.txt (UTF-8 encoding is required)",
        );
        format!("{what}: {e}")
    })?;
    let config = config::parse(&text).map_err(|e| {
        let what = tr("ошибка в gestures.txt", "error in gestures.txt");
        format!("{what}, {}", e.message(lang()))
    })?;
    CONFIG.set(config);
    Ok(())
}

/// Можно ли начать жест в точке `pt`.
/// Проверяются и окно под курсором (оно получило бы правый клик),
/// и активное окно (оно получит клавиши).
fn allowed(pt: POINT) -> bool {
    let windows = [target::window_at(pt), target::foreground()];
    if FULLSCREEN_PAUSE.get() && windows.iter().any(|&w| target::is_fullscreen(w)) {
        return false;
    }
    let names = windows.map(target::process_name);
    CONFIG.with_borrow(|c| !names.iter().any(|n| c.is_excluded(n)))
}

fn post(message: u32, lparam: LPARAM) {
    // Сообщения идут окну, а не потоку: так они не теряются, пока открыто меню.
    unsafe { PostMessageW(MAIN.get(), message, 0, lparam) };
}

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        if info.dwExtraInfo != input::OWN_EVENT {
            let pt = info.pt;
            let swallow = match wparam as u32 {
                WM_RBUTTONDOWN => {
                    let start = allowed(pt);
                    ACTIVE.set(start.then(|| Recognizer::new(pt.x, pt.y)));
                    // Заодно убирает линию, оставшуюся от прерванного жеста.
                    post(MSG_START, 0);
                    if start {
                        trail::begin(pt);
                    }
                    start
                }
                WM_MOUSEMOVE => {
                    let drawing = ACTIVE
                        .with_borrow_mut(|a| a.as_mut().map(|r| r.push(pt.x, pt.y)).is_some());
                    if drawing && trail::add(pt) {
                        post(MSG_MOVE, 0);
                    }
                    false // курсор должен двигаться
                }
                WM_RBUTTONUP => match ACTIVE.take() {
                    Some(r) => {
                        // Действие выполняется вне хука: он должен отвечать быстро.
                        let finished = Box::into_raw(Box::new(r.pattern().to_string()));
                        if unsafe { PostMessageW(MAIN.get(), MSG_FINISH, 0, finished as LPARAM) }
                            == 0
                        {
                            drop(unsafe { Box::from_raw(finished) });
                        }
                        true
                    }
                    None => false,
                },
                _ => false,
            };
            if swallow {
                return 1;
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

fn finish(pattern: &str) {
    if pattern.is_empty() {
        // Мышь почти не двигалась — это обычный правый клик.
        input::right_click();
        return;
    }
    let action = CONFIG.with_borrow(|c| c.action(pattern).cloned());
    if let Some(action) = action {
        input::perform(&action);
    }
}

unsafe extern "system" fn main_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        MSG_START => unsafe {
            if ACTIVE.with_borrow(Option::is_some) {
                SetTimer(hwnd, IDLE_TIMER, IDLE_MS, None);
            }
            trail::hide();
        },
        MSG_MOVE => unsafe {
            if ACTIVE.with_borrow(Option::is_some) {
                SetTimer(hwnd, IDLE_TIMER, IDLE_MS, None);
                trail::update();
            }
        },
        MSG_FINISH => {
            unsafe { KillTimer(hwnd, IDLE_TIMER) };
            let pattern = unsafe { Box::from_raw(lparam as *mut String) };
            trail::hide();
            finish(&pattern);
        }
        WM_TIMER if wparam == IDLE_TIMER => {
            unsafe { KillTimer(hwnd, IDLE_TIMER) };
            ACTIVE.set(None);
            trail::hide();
        }
        MSG_TRAY => {
            if matches!(lparam as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
                tray::show_menu(hwnd);
            }
        }
        WM_DESTROY => unsafe {
            tray::remove(hwnd);
            PostQuitMessage(0);
        },
        _ if msg != 0 && msg == TASKBAR_CREATED.get() => tray::add(hwnd),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    0
}

fn create_main_window(instance: HINSTANCE) -> HWND {
    let class = wide("KukuMouseGesturesMain");
    unsafe {
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(main_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        // Окно не показывается; оно принимает сообщения и держит значок в трее.
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    }
}

pub fn run() {
    unsafe {
        // Координаты хука и линии должны совпадать при любом масштабе экрана.
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let name = wide("Local\\KukuMouseGestures");
        let mutex = CreateMutexW(null(), 0, name.as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            message_box(tr(
                "Программа уже запущена: её значок находится возле часов.",
                "The program is already running: look for its icon near the clock.",
            ));
            return;
        }

        if let Err(e) = load_config() {
            let what = tr("Программа не запущена", "The program did not start");
            message_box(&format!("{what}: {e}"));
            return;
        }

        let instance = GetModuleHandleW(null());
        let hwnd = create_main_window(instance);
        if hwnd.is_null() || !trail::create(instance) {
            message_box(tr(
                "Не удалось создать окно программы.",
                "Cannot create the program window.",
            ));
            return;
        }
        MAIN.set(hwnd);

        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), instance, 0);
        if hook.is_null() {
            message_box(tr(
                "Не удалось установить перехват мыши.",
                "Cannot install the mouse hook.",
            ));
            return;
        }

        FULLSCREEN_PAUSE.set(registry::fullscreen_pause());
        registry::refresh_autostart();
        let taskbar = wide("TaskbarCreated");
        TASKBAR_CREATED.set(RegisterWindowMessageW(taskbar.as_ptr()));
        tray::add(hwnd);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    }
}
