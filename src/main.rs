//! Kuku Mouse Gestures — жесты мыши для Windows.

// Без окна консоли: программа живёт в области уведомлений.
#![cfg_attr(not(test), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod config;
mod gesture;
mod lang;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Kuku Mouse Gestures works only on Windows");
    std::process::exit(1);
}
