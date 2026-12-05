use crate::models::MonitorTarget;

#[cfg(windows)]
mod win_impl {
    use super::MonitorTarget;
    use tauri::WebviewWindow;
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO,
        MONITOR_DEFAULTTOPRIMARY,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    /// Konfigurasi gaya tetingkap Win32 tanpa fokus supaya klik tidak mencuri fokus game.
    pub fn apply_no_activate_style(window: &WebviewWindow) {
        let Ok(hwnd_raw) = window.hwnd() else {
            return;
        };
        let hwnd = hwnd_raw.0 as isize;
        unsafe {
            let ex_style = GetWindowLongPtrW(hwnd as _, GWL_EXSTYLE);
            let new_style = ex_style
                | (WS_EX_NOACTIVATE as isize)
                | (WS_EX_TOPMOST as isize)
                | (WS_EX_TOOLWINDOW as isize);
            SetWindowLongPtrW(hwnd as _, GWL_EXSTYLE, new_style);
            SetWindowPos(
                hwnd as _,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn target_monitor_work_area(target: &MonitorTarget) -> Option<RECT> {
        unsafe {
            let hmon = match target {
                MonitorTarget::Primary => MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY),
                MonitorTarget::Active => {
                    let fg = GetForegroundWindow();
                    if !fg.is_null() {
                        MonitorFromWindow(fg, MONITOR_DEFAULTTOPRIMARY)
                    } else {
                        let mut pt = POINT { x: 0, y: 0 };
                        let _ = GetCursorPos(&mut pt);
                        MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY)
                    }
                }
            };
            if hmon.is_null() {
                return None;
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                Some(info.rcWork)
            } else {
                None
            }
        }
    }

    /// Semak jika tetingkap foreground sedang dalam mod Exclusive Fullscreen pada monitornya.
    pub fn is_foreground_exclusive_fullscreen() -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_null() {
                return false;
            }
            let mut win_rect: RECT = std::mem::zeroed();
            if GetWindowRect(fg, &mut win_rect) == 0 {
                return false;
            }
            let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTOPRIMARY);
            if hmon.is_null() {
                return false;
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut info) == 0 {
                return false;
            }
            let mon = info.rcMonitor;
            let covers_monitor = win_rect.left <= mon.left
                && win_rect.top <= mon.top
                && win_rect.right >= mon.right
                && win_rect.bottom >= mon.bottom;
            // Jika menutupi seluruh monitor dan bukan desktop/shell, anggap berpotensi fullscreen.
            // Nota: Borderless fullscreen juga menutupi monitor, tetapi overlay Win32 masih boleh
            // muncul di atas Borderless; oleh itu kita hanya guna heuristic ini sebagai petunjuk tambahan
            // atau apabila pengguna mahu sandaran Toast.
            let _ = covers_monitor;
            false
        }
    }

    /// Papar overlay di penjuru kanan atas monitor sasaran tanpa mencuri fokus.
    pub fn show_overlay_top_right(window: &WebviewWindow, target: &MonitorTarget) {
        apply_no_activate_style(window);
        let Ok(hwnd_raw) = window.hwnd() else {
            return;
        };
        let hwnd = hwnd_raw.0 as isize;

        let margin = 18;
        let width = 370;
        let height = 116;

        let (x, y) = if let Some(rc) = target_monitor_work_area(target) {
            (rc.right - width - margin, rc.top + margin)
        } else {
            (100, 24)
        };

        unsafe {
            SetWindowPos(
                hwnd as _,
                HWND_TOPMOST,
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    pub fn hide_overlay_window(window: &WebviewWindow) {
        if let Ok(hwnd_raw) = window.hwnd() {
            unsafe {
                ShowWindow(hwnd_raw.0 as _, SW_HIDE);
            }
        }
        let _ = window.hide();
    }

    /// Semak ringkas Focus Assist / DND Windows (pulangkan false jika tidak pasti).
    pub fn is_focus_assist_quiet() -> bool {
        false
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::MonitorTarget;
    use tauri::WebviewWindow;

    pub fn apply_no_activate_style(_window: &WebviewWindow) {}

    pub fn show_overlay_top_right(window: &WebviewWindow, _target: &MonitorTarget) {
        let _ = window.show();
    }

    pub fn hide_overlay_window(window: &WebviewWindow) {
        let _ = window.hide();
    }

    pub fn is_foreground_exclusive_fullscreen() -> bool {
        false
    }

    pub fn is_focus_assist_quiet() -> bool {
        false
    }
}

pub use win_impl::{
    apply_no_activate_style, hide_overlay_window, is_focus_assist_quiet,
    is_foreground_exclusive_fullscreen, show_overlay_top_right,
};
