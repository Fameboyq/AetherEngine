use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub struct TrayHandles {
    pub _tray: TrayIcon,
    pub open_id: String,
    pub toggle_pause_id: String,
    pub toggle_mute_id: String,
    pub next_wallpaper_id: String,
    pub quit_id: String,
}

/// Generates a crisp 32x32 RGBA geometric AetherEngine icon at runtime (no external .ico asset required).
fn generate_tray_icon() -> Icon {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];

    let cx = 15.5f32;
    let cy = 15.5f32;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;
            let dx = fx - cx;
            let dy = fy - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * size + x) * 4;

            // Rounded obsidian square badge
            let adx = dx.abs();
            let ady = dy.abs();
            let rx = (adx - 10.5).max(0.0);
            let ry = (ady - 10.5).max(0.0);
            let corner_dist = (rx * rx + ry * ry).sqrt();
            let inside_badge = adx <= 14.5 && ady <= 14.5 && corner_dist <= 4.0;

            if !inside_badge {
                continue;
            }

            // Base obsidian background (#0E131B)
            let mut r = 14u8;
            let mut g = 19u8;
            let mut b = 27u8;
            let a = 255u8;

            // Subtle 1px outer ring highlight
            if adx > 13.4 || ady > 13.4 || corner_dist > 3.0 {
                r = 38;
                g = 54;
                b = 74;
            }

            // Crisp geometric 'A' / prism emblem in electric sky-cyan (#38BDF8)
            let norm_x = (fx - cx) / 10.0;
            let norm_y = (fy - cy) / 10.0;

            // Outer diamond/ring
            if (dist - 8.6).abs() < 1.35 {
                r = 56;
                g = 189;
                b = 248;
            }

            // Inner stylized prism apex
            let on_left_leg = (norm_y - (norm_x * 1.9 + 0.55)).abs() < 0.24
                && norm_y > -0.58
                && norm_y < 0.58
                && norm_x <= 0.05;
            let on_right_leg = (norm_y - (-norm_x * 1.9 + 0.55)).abs() < 0.24
                && norm_y > -0.58
                && norm_y < 0.58
                && norm_x >= -0.05;
            let on_bar = (norm_y - 0.16).abs() < 0.14 && norm_x.abs() < 0.34;

            if on_left_leg || on_right_leg || on_bar {
                r = 240;
                g = 248;
                b = 255;
            }

            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
        }
    }

    Icon::from_rgba(rgba, size as u32, size as u32).expect("valid tray icon RGBA")
}

pub fn create_tray() -> Result<TrayHandles, String> {
    let menu = Menu::new();
    let open_item = MenuItem::new("Open AetherEngine", true, None);
    let toggle_pause = MenuItem::new("Pause / Resume Wallpaper", true, None);
    let toggle_mute = MenuItem::new("Mute / Unmute Audio", true, None);
    let next_item = MenuItem::new("Next Wallpaper", true, None);
    let quit_item = MenuItem::new("Quit AetherEngine", true, None);

    let open_id = open_item.id().0.clone();
    let toggle_pause_id = toggle_pause.id().0.clone();
    let toggle_mute_id = toggle_mute.id().0.clone();
    let next_wallpaper_id = next_item.id().0.clone();
    let quit_id = quit_item.id().0.clone();

    let _ = menu.append(&open_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&toggle_pause);
    let _ = menu.append(&toggle_mute);
    let _ = menu.append(&next_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&quit_item);

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("AetherEngine — Live Wallpaper Studio")
        .with_icon(generate_tray_icon())
        .build()
        .map_err(|e| format!("Failed to create tray icon: {e}"))?;

    Ok(TrayHandles {
        _tray: tray,
        open_id,
        toggle_pause_id,
        toggle_mute_id,
        next_wallpaper_id,
        quit_id,
    })
}

pub fn poll_menu_event() -> Option<String> {
    MenuEvent::receiver().try_recv().ok().map(|e| e.id.0)
}

pub fn poll_tray_double_click() -> bool {
    while let Ok(event) = TrayIconEvent::receiver().try_recv() {
        if matches!(event, TrayIconEvent::DoubleClick { .. } | TrayIconEvent::Click { .. }) {
            return true;
        }
    }
    false
}
