//! Линия жеста: прозрачное окно поверх всех, сквозь которое проходит мышь.

use std::cell::{Cell, RefCell};
use std::mem::zeroed;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::wide;

/// Цвета в формате 0x00BBGGRR.
const BLUE: COLORREF = 0x00FF_781E;
/// Этот цвет окна полностью прозрачен.
const TRANSPARENT_KEY: COLORREF = 0;
const WIDTH: i32 = 3;
/// Движение меньше этого — обычный клик, линия не показывается.
const SHOW_AFTER: i32 = 10;
const MAX_POINTS: usize = 4000;

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(null_mut()) };
    /// Точки линии в экранных координатах.
    static POINTS: RefCell<Vec<POINT>> = const { RefCell::new(Vec::new()) };
    /// Сколько точек уже отмечено для перерисовки.
    static PAINTED: Cell<usize> = const { Cell::new(0) };
}

pub fn begin(pt: POINT) {
    POINTS.with_borrow_mut(|p| {
        p.clear();
        p.push(pt);
    });
    PAINTED.set(0);
}

/// Добавляет точку; возвращает true, если линию пора обновить.
pub fn add(pt: POINT) -> bool {
    POINTS.with_borrow_mut(|p| {
        let (Some(&first), Some(&last)) = (p.first(), p.last()) else {
            return false;
        };
        if (pt.x - last.x).abs().max((pt.y - last.y).abs()) < 2 || p.len() >= MAX_POINTS {
            return false;
        }
        p.push(pt);
        p.len() > 2 || (pt.x - first.x).abs().max((pt.y - first.y).abs()) >= SHOW_AFTER
    })
}

pub fn create(instance: HINSTANCE) -> bool {
    let class = wide("KukuMouseGesturesTrail");
    unsafe {
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(trail_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return false;
        }
        SetLayeredWindowAttributes(hwnd, TRANSPARENT_KEY, 0, LWA_COLORKEY);
        WINDOW.set(hwnd);
        true
    }
}

/// Левый верхний угол всех мониторов.
fn origin() -> POINT {
    unsafe {
        POINT {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
        }
    }
}

/// Показывает окно (если ещё скрыто) и перерисовывает новые отрезки.
pub fn update() {
    let hwnd = WINDOW.get();
    let count = POINTS.with_borrow(Vec::len);
    let farthest = POINTS.with_borrow(|p| {
        p.first().map_or(0, |f| {
            p.iter()
                .map(|q| (q.x - f.x).abs().max((q.y - f.y).abs()))
                .max()
                .unwrap_or(0)
        })
    });
    if farthest < SHOW_AFTER {
        return;
    }
    unsafe {
        let zero = origin();
        if IsWindowVisible(hwnd) == 0 {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                zero.x,
                zero.y,
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            PAINTED.set(0);
        }
        let from = PAINTED.get().saturating_sub(1);
        let new: Vec<POINT> = POINTS.with_borrow(|p| p.get(from..).unwrap_or(&[]).to_vec());
        for pair in new.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let rect = RECT {
                left: a.x.min(b.x) - zero.x - WIDTH,
                top: a.y.min(b.y) - zero.y - WIDTH,
                right: a.x.max(b.x) - zero.x + WIDTH + 1,
                bottom: a.y.max(b.y) - zero.y + WIDTH + 1,
            };
            InvalidateRect(hwnd, &rect, 0);
        }
        PAINTED.set(count);
    }
}

/// Прячет линию и освобождает память изображения, уменьшая окно.
pub fn hide() {
    let hwnd = WINDOW.get();
    unsafe {
        if IsWindowVisible(hwnd) != 0 {
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                1,
                1,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_HIDEWINDOW,
            );
        }
    }
    PAINTED.set(0);
}

unsafe extern "system" fn trail_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => unsafe {
            let zero = origin();
            let points: Vec<POINT> = POINTS.with_borrow(|p| {
                p.iter()
                    .map(|q| POINT {
                        x: q.x - zero.x,
                        y: q.y - zero.y,
                    })
                    .collect()
            });
            let mut paint: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            FillRect(dc, &paint.rcPaint, GetStockObject(BLACK_BRUSH) as HBRUSH);
            let pen = CreatePen(PS_SOLID, WIDTH, BLUE);
            let old = SelectObject(dc, pen as HGDIOBJ);
            Polyline(dc, points.as_ptr(), points.len() as i32);
            SelectObject(dc, old);
            DeleteObject(pen as HGDIOBJ);
            EndPaint(hwnd, &paint);
            0
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
