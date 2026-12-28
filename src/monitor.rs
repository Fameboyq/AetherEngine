use std::mem::size_of;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, IsWindowVisible,
};

pub struct SystemMonitor {
    sys: System,
    pid: Pid,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            sys: System::new(),
            pid: Pid::from_u32(std::process::id()),
        }
    }

    pub fn memory_mb(&mut self) -> f64 {
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[self.pid]),
            true,
            ProcessRefreshKind::new().with_memory(),
        );
        self.sys
            .process(self.pid)
            .map(|p| (p.memory() as f64) / (1024.0 * 1024.0))
            .unwrap_or(18.0)
    }

    /// Detects both exclusive DirectX/Vulkan fullscreen games AND borderless fullscreen apps,
    /// ignoring the Windows desktop (Progman / WorkerW / Taskbar) and AetherEngine itself.
    pub fn is_fullscreen_active(&self, studio_hwnd: isize) -> bool {
        unsafe {
            // Fast Windows Shell query for D3D/presentation fullscreen state
            if let Ok(state) = SHQueryUserNotificationState() {
                if state == QUNS_RUNNING_D3D_FULL_SCREEN
                    || state == QUNS_BUSY
                    || state == QUNS_PRESENTATION_MODE
                {
                    return true;
                }
            }

            // Borderless fullscreen check
            let fg = GetForegroundWindow();
            if fg.0.is_null() || fg.0 as isize == studio_hwnd || !IsWindowVisible(fg).as_bool() {
                return false;
            }

            let mut class_buf = [0u16; 128];
            let len = GetClassNameW(fg, &mut class_buf);
            if len > 0 {
                let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
                if matches!(
                    class_name.as_str(),
                    "Progman"
                        | "WorkerW"
                        | "Shell_TrayWnd"
                        | "Shell_SecondaryTrayWnd"
                        | "Windows.UI.Core.CoreWindow"
                        | "NotifyIconOverflowWindow"
                ) {
                    return false;
                }
            }

            let mut win_rect = RECT::default();
            if GetWindowRect(fg, &mut win_rect).is_err() {
                return false;
            }

            let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            let mut minfo = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(hmon, &mut minfo).as_bool() {
                return false;
            }

            let m = minfo.rcMonitor;
            let covers_monitor = win_rect.left <= m.left
                && win_rect.top <= m.top
                && win_rect.right >= m.right
                && win_rect.bottom >= m.bottom;

            // Ignore tiny/invalid windows
            let width = win_rect.right - win_rect.left;
            let height = win_rect.bottom - win_rect.top;
            covers_monitor && width >= 800 && height >= 600
        }
    }

    pub fn is_on_battery(&self) -> bool {
        unsafe {
            let mut status = SYSTEM_POWER_STATUS::default();
            if GetSystemPowerStatus(&mut status).is_ok() {
                // ACLineStatus == 0 means Offline (Battery), 1 = Online, 255 = Unknown
                return status.ACLineStatus == 0;
            }
            false
        }
    }

    pub fn is_studio_foreground(&self, studio_hwnd: isize) -> bool {
        unsafe {
            let fg: HWND = GetForegroundWindow();
            fg.0 as isize == studio_hwnd
        }
    }
}
