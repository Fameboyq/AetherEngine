use std::mem::size_of;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, ScreenToClient, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW,
    SendMessageTimeoutW, SetParent, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
    GWL_STYLE, HWND_TOP, SMTO_NORMAL, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
    WS_CAPTION, WS_CHILD, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX,
    WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
};

use crate::models::MonitorInfo;

/// Applies Windows 11 dark titlebar & custom obsidian caption color (#0A0B0E) to the main Studio window.
pub fn apply_dark_titlebar(hwnd_raw: isize) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let dark: BOOL = BOOL(1);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            size_of::<BOOL>() as u32,
        );

        // COLORREF is 0x00BBGGRR for #0A0B0E -> R=0x0A, G=0x0B, B=0x0E
        let caption_color: u32 = 0x000E0B0A;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const _ as *const _,
            size_of::<u32>() as u32,
        );
    }
}

/// Enumerates all active displays with exact virtual desktop coordinates.
pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();

    unsafe extern "system" fn enum_proc(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _lprect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;

        if GetMonitorInfoW(hmonitor, &mut info.monitorInfo as *mut _ as *mut _).as_bool() {
            let rc = info.monitorInfo.rcMonitor;
            let is_primary = (info.monitorInfo.dwFlags & 1) != 0;
            let raw_name: String = info
                .szDevice
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| char::from_u32(c as u32).unwrap_or('?'))
                .collect();
            let id = list.len();
            let friendly = if is_primary {
                format!("Display {} (Primary)", id + 1)
            } else {
                format!("Display {} ({})", id + 1, raw_name.trim_start_matches(r"\\.\"))
            };

            list.push(MonitorInfo {
                id,
                name: friendly,
                x: rc.left,
                y: rc.top,
                width: (rc.right - rc.left).max(1),
                height: (rc.bottom - rc.top).max(1),
                is_primary,
            });
        }
        BOOL(1)
    }

    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_proc),
            LPARAM(&mut monitors as *mut _ as isize),
        );
    }

    if monitors.is_empty() {
        monitors.push(MonitorInfo {
            id: 0,
            name: "Display 1 (Primary)".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
        });
    }

    monitors
}

pub fn resolve_target_rect(monitor_target: &str, monitors: &[MonitorInfo]) -> (i32, i32, i32, i32) {
    if monitor_target == "all" {
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let w = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1920);
            let h = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1080);
            return (x, y, w, h);
        }
    }

    if let Ok(idx) = monitor_target.parse::<usize>() {
        if let Some(m) = monitors.get(idx) {
            return (m.x, m.y, m.width, m.height);
        }
    }

    if let Some(primary) = monitors.iter().find(|m| m.is_primary).or_else(|| monitors.first()) {
        return (primary.x, primary.y, primary.width, primary.height);
    }

    (0, 0, 1920, 1080)
}

/// Finds the desktop WorkerW window behind icons.
/// Supports both Windows 10 / Win11 23H2 (top-level WorkerW sibling) AND Windows 11 24H2 (WorkerW child inside Progman).
fn find_desktop_worker_w() -> Option<HWND> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok()?;

        // Ask Explorer to spawn the WorkerW behind desktop icons
        let mut result: usize = 0;
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0x0000_000D),
            LPARAM(0x0000_0001),
            SMTO_NORMAL,
            1000,
            Some(&mut result),
        );

        // Method 1: Classic Windows 10 & Windows 11 <= 23H2 (WorkerW sibling of the WorkerW holding SHELLDLL_DefView)
        let mut worker_w = HWND::default();
        unsafe extern "system" fn enum_top_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let def_view =
                FindWindowExW(hwnd, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null());
            if let Ok(dv) = def_view {
                if !dv.0.is_null() {
                    if let Ok(next_worker) =
                        FindWindowExW(HWND::default(), hwnd, w!("WorkerW"), PCWSTR::null())
                    {
                        if !next_worker.0.is_null() {
                            let target = &mut *(lparam.0 as *mut HWND);
                            *target = next_worker;
                            return BOOL(0);
                        }
                    }
                }
            }
            BOOL(1)
        }

        let _ = EnumWindows(
            Some(enum_top_windows),
            LPARAM(&mut worker_w as *mut _ as isize),
        );

        if !worker_w.0.is_null() {
            return Some(worker_w);
        }

        // Method 2: Windows 11 24H2+ where WorkerW is a child directly inside Progman behind SHELLDLL_DefView
        if let Ok(def_view) =
            FindWindowExW(progman, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null())
        {
            if !def_view.0.is_null() {
                if let Ok(child_worker) =
                    FindWindowExW(progman, def_view, w!("WorkerW"), PCWSTR::null())
                {
                    if !child_worker.0.is_null() {
                        return Some(child_worker);
                    }
                }
            }
        }

        if let Ok(any_child_worker) =
            FindWindowExW(progman, HWND::default(), w!("WorkerW"), PCWSTR::null())
        {
            if !any_child_worker.0.is_null() {
                return Some(any_child_worker);
            }
        }

        // Final safe fallback: Progman itself
        if !progman.0.is_null() {
            return Some(progman);
        }

        None
    }
}

/// Attaches a borderless WebView2 host window cleanly behind the Windows desktop icons on the target monitor rect.
pub fn attach_wallpaper_to_desktop(
    hwnd_raw: isize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> bool {
    let Some(parent) = find_desktop_worker_w() else {
        return false;
    };

    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);

        // Strip window chrome & make it a clean child surface
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let remove_style = (WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_POPUP).0;
        let new_style = (style & !remove_style) | (WS_CHILD | WS_VISIBLE).0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, new_style as isize);

        // Hide from taskbar & Alt+Tab
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let new_ex_style = (ex_style & !WS_EX_APPWINDOW.0) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE).0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style as isize);

        let _ = SetParent(hwnd, parent);

        // Convert screen coordinates into parent WorkerW client space (essential for multi-monitor negative X/Y)
        let mut pt = POINT { x, y };
        let _ = ScreenToClient(parent, &mut pt);

        let _ = SetWindowPos(
            hwnd,
            HWND_TOP,
            pt.x,
            pt.y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        true
    }
}

/// Repositions an already attached wallpaper window when switching monitors.
pub fn reposition_wallpaper(hwnd_raw: isize, x: i32, y: i32, width: i32, height: i32) {
    let Some(parent) = find_desktop_worker_w() else {
        return;
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let mut pt = POINT { x, y };
        let _ = ScreenToClient(parent, &mut pt);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOP,
            pt.x,
            pt.y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
    }
}

/// Returns cursor coordinates normalized to [0.0..1.0] relative to the wallpaper monitor rect.
pub fn get_cursor_normalized(rect: (i32, i32, i32, i32)) -> Option<(f32, f32)> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            let (rx, ry, rw, rh) = rect;
            if rw > 0 && rh > 0 {
                let nx = ((pt.x - rx) as f32 / rw as f32).clamp(0.0, 1.0);
                let ny = ((pt.y - ry) as f32 / rh as f32).clamp(0.0, 1.0);
                return Some((nx, ny));
            }
        }
        None
    }
}
