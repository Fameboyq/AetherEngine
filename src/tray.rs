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

const APP_ICON_RGBA_64: &[u8] = include_bytes!("../assets/icon_64.rgba");

fn load_tray_icon() -> Icon {
    Icon::from_rgba(APP_ICON_RGBA_64.to_vec(), 64, 64).expect("valid embedded 64x64 RGBA icon")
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
        .with_icon(load_tray_icon())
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
