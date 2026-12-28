use std::mem::size_of;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR,
    DWMWA_NCRENDERING_POLICY, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, ScreenToClient, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetClientRect, GetCursorPos, GetSystemMetrics,
    SendMessageTimeoutW, SetParent, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
    GWL_STYLE, HWND_TOP, SMTO_NORMAL, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
    WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_VISIBLE,
};

use crate::models::MonitorInfo;

/// Applies native Windows 11 rounded corners, dark frame, and subtle neutral border to the frameless Studio window.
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

        let caption_color: u32 = 0x000B0909;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const _ as *const _,
            size_of::<u32>() as u32,
        );

        let round = DWMWCP_ROUND.0 as u32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &round as *const _ as *const _,
            size_of::<u32>() as u32,
        );

        // Subtle monochrome zinc border (#242428)
        let border_color: u32 = 0x00282424;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_color as *const _ as *const _,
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

/// Strips all Windows 11 DWM borders, rounded corners, and non-client frame rendering from the wallpaper surface.
fn disable_dwm_chrome(hwnd: HWND) {
    unsafe {
        let nc_disabled = DWMNCRP_DISABLED.0 as u32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            &nc_disabled as *const _ as *const _,
            size_of::<u32>() as u32,
        );

        let no_round = DWMWCP_DONOTROUND.0 as u32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &no_round as *const _ as *const _,
            size_of::<u32>() as u32,
        );

        // DWMWA_COLOR_NONE = 0xFFFFFFFE removes the 1px Windows 11 hairline border completely
        let no_border: u32 = 0xFFFF_FFFE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &no_border as *const _ as *const _,
            size_of::<u32>() as u32,
        );
    }
}

/// Attaches a borderless WebView2 host window cleanly behind the Windows desktop icons on the target monitor rect.
/// Returns the exact client (width, height) achieved.
pub fn attach_wallpaper_to_desktop(
    hwnd_raw: isize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> (bool, u32, u32) {
    let Some(parent) = find_desktop_worker_w() else {
        return (false, width.max(1) as u32, height.max(1) as u32);
    };

    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);

        // Replace styles cleanly: ZERO WS_BORDER, WS_DLGFRAME, WS_CAPTION, WS_THICKFRAME, WS_EX_WINDOWEDGE
        let clean_style = (WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN).0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, clean_style as isize);

        let clean_ex_style = (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE).0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, clean_ex_style as isize);

        disable_dwm_chrome(hwnd);

        let _ = SetParent(hwnd, parent);

        // Convert screen coordinates into parent WorkerW client space (essential for multi-monitor negative X/Y)
        let mut pt = POINT { x, y };
        let _ = ScreenToClient(parent, &mut pt);

        let _ = SetWindowPos(
            hwnd,
            HWND_TOP,
            pt.x - 1,
            pt.y - 1,
            width + 2,
            height + 2,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let mut client = RECT::default();
        if GetClientRect(hwnd, &mut client).is_ok() && client.right > 0 && client.bottom > 0 {
            return (true, client.right as u32, client.bottom as u32);
        }
        (true, width.max(1) as u32, height.max(1) as u32)
    }
}

/// Repositions an already attached wallpaper window when switching monitors.
pub fn reposition_wallpaper(hwnd_raw: isize, x: i32, y: i32, width: i32, height: i32) -> (u32, u32) {
    let Some(parent) = find_desktop_worker_w() else {
        return (width.max(1) as u32, height.max(1) as u32);
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let mut pt = POINT { x, y };
        let _ = ScreenToClient(parent, &mut pt);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOP,
            pt.x - 1,
            pt.y - 1,
            width + 2,
            height + 2,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );
        let mut client = RECT::default();
        if GetClientRect(hwnd, &mut client).is_ok() && client.right > 0 && client.bottom > 0 {
            return (client.right as u32, client.bottom as u32);
        }
        (width.max(1) as u32, height.max(1) as u32)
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
