//! The Win32 side: a borderless window that still has Snap Layouts.
//!
//! winit 0.30 leaves `WS_CAPTION` on an undecorated window and hides the frame by spreading the
//! client area over it; on some systems the content is then drawn about 30 px low and clicks land
//! off. The styles are stripped from every undecorated winit window of this process, each frame
//! since winit puts them back. Those windows are also subclassed so that the maximize button the
//! app draws answers `HTMAXBUTTON`, which is what makes Windows offer Snap Layouts over it.
//! Without a caption Windows maximizes a window over the taskbar, so [`clear_taskbar`] undoes that.

#![allow(unsafe_code)]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use crate::taskbar::{self, Edges};

use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::{InvalidateRect, ScreenToClient},
    System::Threading::GetCurrentProcessId,
    UI::{
        Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT},
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetClientRect, GetWindowLongPtrW, GetWindowThreadProcessId,
            IsZoomed, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_STYLE, HTMAXBUTTON,
            SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_MAXIMIZE,
            SW_RESTORE, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP,
            WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WS_BORDER, WS_CAPTION, WS_MAXIMIZEBOX, WS_THICKFRAME,
        },
    },
};

const SUBCLASS: usize = 0x4E44_4C43;
/// The top edge stays the window's resize border.
const RESIZE_EDGE: i32 = 4;

/// The maximize button in physical pixels, as distances from the client area's right edge (left,
/// right) and from its top (top, bottom), stored as `f32` bits.
static BUTTON: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
static HOVER: AtomicBool = AtomicBool::new(false);
static PRESSED: AtomicBool = AtomicBool::new(false);

/// Records where the maximize button is, keeps this process's custom-frame windows set up and
/// returns whether Windows has the pointer on that button, hovering and pressed.
pub(crate) fn sync(button: [f32; 4]) -> (bool, bool) {
    for (slot, value) in BUTTON.iter().zip(button) {
        slot.store(value.to_bits(), Relaxed);
    }
    // SAFETY: `each_window` only reads and updates the windows it is handed, on the UI thread
    // that owns them, which is the thread drawing this frame.
    unsafe {
        EnumWindows(Some(each_window), 0);
    }
    (HOVER.load(Relaxed), PRESSED.load(Relaxed))
}

unsafe extern "system" fn each_window(hwnd: HWND, _: LPARAM) -> i32 {
    // SAFETY: `hwnd` is the live window `EnumWindows` passed; the buffers outlive the calls.
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(hwnd, &mut process);
        if process != GetCurrentProcessId() {
            return 1;
        }
        let mut class = [0u16; 32];
        let length = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        let length = usize::try_from(length).unwrap_or(0);
        // winit's default window class.
        if class
            .get(..length)
            .is_some_and(|c| c.iter().copied().eq("Window Class".encode_utf16()))
        {
            adopt(hwnd);
        }
    }
    1
}

/// Strips the caption from a resizable undecorated winit window and subclasses it.
///
/// # Safety
/// `hwnd` must be a live window of the calling thread.
unsafe fn adopt(hwnd: HWND) {
    // SAFETY: see the function's contract.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        // A decorated window draws its own buttons; winit's undecorated ones have no system menu
        // drawn but keep these styles.
        if style & WS_THICKFRAME == 0 || decorated(hwnd) {
            return;
        }
        SetWindowSubclass(hwnd, Some(procedure), SUBCLASS, 0);
        let bare = borderless(style);
        if bare != style {
            // `as _`: on 32-bit Windows this is `SetWindowLongW`, which takes an `i32`.
            SetWindowLongPtrW(hwnd, GWL_STYLE, bare as _);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        clear_taskbar(hwnd);
    }
}

/// Moves a maximized window off the taskbar when it covers its whole monitor.
///
/// # Safety
/// `hwnd` must be a live window of the calling thread.
unsafe fn clear_taskbar(hwnd: HWND) {
    use windows_sys::Win32::{
        Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        },
        UI::{
            Shell::{SHAppBarMessage, ABM_GETAUTOHIDEBAREX, APPBARDATA},
            WindowsAndMessaging::{GetWindowRect, SWP_NOCOPYBITS},
        },
    };
    let edges = |r: RECT| -> Edges { [r.left, r.top, r.right, r.bottom] };
    // SAFETY: the structures are plain data, sized as each call asks, and outlive the calls.
    unsafe {
        if IsZoomed(hwnd) == 0 {
            return;
        }
        let mut window: RECT = std::mem::zeroed();
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(hwnd, &mut window) == 0 || GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
        let (window, monitor, work) = (edges(window), edges(info.rcMonitor), edges(info.rcWork));
        // `ABE_LEFT`, `ABE_TOP`, `ABE_RIGHT` and `ABE_BOTTOM` are 0 to 3, the order of `Edges`.
        // The shell is only asked while the window covers the monitor, which a corrected one
        // does not.
        let covers = window[0] <= monitor[0]
            && window[1] <= monitor[1]
            && window[2] >= monitor[2]
            && window[3] >= monitor[3];
        if !covers {
            return;
        }
        let hidden = [0, 1, 2, 3].map(|edge| {
            let mut bar: APPBARDATA = std::mem::zeroed();
            bar.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            bar.uEdge = edge;
            bar.rc = info.rcMonitor;
            work == monitor && SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut bar) != 0
        });
        if let Some([left, top, right, bottom]) = taskbar::clear(window, monitor, work, hidden) {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                left,
                top,
                right.saturating_sub(left),
                bottom.saturating_sub(top),
                SWP_FRAMECHANGED | SWP_NOCOPYBITS | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
    }
}

/// Whether the window shows a title bar of its own: its client area starts below its top edge.
///
/// # Safety
/// `hwnd` must be a live window.
unsafe fn decorated(hwnd: HWND) -> bool {
    use windows_sys::Win32::{
        Graphics::Gdi::ClientToScreen, UI::WindowsAndMessaging::GetWindowRect,
    };
    // SAFETY: the out-parameters are locals that outlive the calls.
    unsafe {
        let mut window: RECT = std::mem::zeroed();
        let mut origin = POINT { x: 0, y: 0 };
        if GetWindowRect(hwnd, &mut window) == 0 || ClientToScreen(hwnd, &mut origin) == 0 {
            return true;
        }
        // A title bar is far taller than the sizing border a maximized window keeps off screen.
        IsZoomed(hwnd) == 0 && origin.y - window.top > 16
    }
}

/// `style` without the title bar and border. `WS_THICKFRAME` and the box styles stay, so edge
/// resizing, Aero snap and the system menu keep working.
fn borderless(style: u32) -> u32 {
    style & !(WS_CAPTION | WS_BORDER)
}

/// Whether the screen point in `lparam` is on the maximize button the app drew.
///
/// # Safety
/// `hwnd` must be a live window.
unsafe fn on_button(hwnd: HWND, lparam: LPARAM) -> bool {
    // SAFETY: the out-parameters are locals that outlive the calls.
    unsafe {
        let mut point = POINT {
            x: i32::from(lparam as u32 as u16 as i16),
            y: i32::from((lparam as u32 >> 16) as u16 as i16),
        };
        let mut client: RECT = std::mem::zeroed();
        if ScreenToClient(hwnd, &mut point) == 0 || GetClientRect(hwnd, &mut client) == 0 {
            return false;
        }
        let [left, right, top, bottom] = [0, 1, 2, 3].map(|i| {
            BUTTON
                .get(i)
                .map_or(0.0, |slot| f32::from_bits(slot.load(Relaxed)))
        });
        let from_right = (client.right - point.x) as f32;
        let y = point.y as f32;
        let edge = if IsZoomed(hwnd) == 0 { RESIZE_EDGE } else { 0 };
        from_right > right && from_right <= left && point.y >= edge && y >= top && y < bottom
    }
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let max = wparam == HTMAXBUTTON as usize;
    // SAFETY: Windows calls this on the window's thread with a live `hwnd`.
    unsafe {
        match message {
            WM_NCHITTEST
                if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_MAXIMIZEBOX != 0
                    && on_button(hwnd, lparam) =>
            {
                return HTMAXBUTTON as LRESULT;
            }
            WM_NCMOUSEMOVE => {
                if HOVER.swap(max, Relaxed) != max {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                if max {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE | TME_NONCLIENT,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut track);
                }
            }
            WM_NCMOUSELEAVE => {
                PRESSED.store(false, Relaxed);
                if HOVER.swap(false, Relaxed) {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            // Handled here, or Windows paints its classic button over the app's.
            WM_NCLBUTTONDOWN if max => {
                PRESSED.store(true, Relaxed);
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            WM_NCLBUTTONUP if max => {
                if PRESSED.swap(false, Relaxed) {
                    HOVER.store(false, Relaxed);
                    ShowWindow(
                        hwnd,
                        if IsZoomed(hwnd) != 0 {
                            SW_RESTORE
                        } else {
                            SW_MAXIMIZE
                        },
                    );
                }
                return 0;
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(hwnd, Some(procedure), SUBCLASS);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::{
        Graphics::Gdi::ClientToScreen,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, SendMessageW, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
        },
    };

    fn lparam(point: POINT) -> LPARAM {
        ((point.y as u16 as u32) << 16 | point.x as u16 as u32) as LPARAM
    }

    #[test]
    fn the_caption_and_border_go_and_resizing_stays() {
        let style = WS_CAPTION | WS_BORDER | WS_THICKFRAME | WS_MAXIMIZEBOX;
        assert_eq!(borderless(style), WS_THICKFRAME | WS_MAXIMIZEBOX);
    }

    #[test]
    fn a_window_answers_maximize_over_the_drawn_button_only() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let style = WS_POPUP | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX | WS_SYSMENU;
        // SAFETY: a window of this thread, destroyed before the test ends.
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                style,
                100,
                100,
                600,
                400,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!hwnd.is_null());
            SetWindowSubclass(hwnd, Some(procedure), SUBCLASS, 0);
            sync([92.0, 46.0, 0.0, 44.0]);
            let mut client: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client);
            let hit = |x: i32, y: i32| {
                let mut point = POINT { x, y };
                ClientToScreen(hwnd, &mut point);
                SendMessageW(hwnd, WM_NCHITTEST, 0, lparam(point))
            };
            assert_eq!(hit(client.right - 69, 22), HTMAXBUTTON as LRESULT);
            assert_ne!(hit(client.right - 23, 22), HTMAXBUTTON as LRESULT);
            assert_ne!(hit(client.right - 69, 80), HTMAXBUTTON as LRESULT);
            assert_ne!(hit(client.right - 69, 1), HTMAXBUTTON as LRESULT);
            DestroyWindow(hwnd);
        }
    }
}
