#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod builtins;
mod desktop;
mod library;
mod models;
mod monitor;
mod protocol;
mod tray;
mod workshop;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon as WindowIcon, WindowBuilder};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

const APP_ICON_RGBA_64: &[u8] = include_bytes!("../assets/icon_64.rgba");

use crate::models::{
    ActivePlayback, AppSettings, AppSnapshot, CreateWallpaperRequest, EngineTelemetry, FitMode,
    MonitorInfo, WorkshopEntry,
};
use crate::monitor::SystemMonitor;

#[derive(Debug)]
enum UserEvent {
    IpcRequest(String),
    IpcReply {
        id: String,
        ok: bool,
        data: Value,
        error: Option<String>,
    },
    TickSystem,
    TickMouse,
    TrayPoll,
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    id: String,
    action: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Debug, Serialize)]
struct IpcResponsePayload {
    id: String,
    ok: bool,
    data: Value,
    error: Option<String>,
}

struct SharedState {
    settings: AppSettings,
    playback: ActivePlayback,
    monitors: Vec<MonitorInfo>,
    telemetry: EngineTelemetry,
    desktop_attached: bool,
    active_rect: (i32, i32, i32, i32),
}

fn main() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    let wp_root = library::wallpapers_dir();
    builtins::ensure_builtins(&wp_root);

    let mut settings = library::load_settings();
    settings.start_with_windows = autostart::is_autostart_enabled();

    // Build EventLoop FIRST so tao activates Per-Monitor DPI Awareness V2
    // BEFORE we query physical monitor dimensions via EnumDisplayMonitors!
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let monitors = desktop::enumerate_monitors();
    let active_rect = desktop::resolve_target_rect(&settings.last_monitor_target, &monitors);

    let mut playback = ActivePlayback::default();
    playback.monitor_target = settings.last_monitor_target.clone();
    playback.wallpaper_id = settings.last_wallpaper_id.clone();

    let state = Arc::new(Mutex::new(SharedState {
        settings: settings.clone(),
        playback: playback.clone(),
        monitors: monitors.clone(),
        telemetry: EngineTelemetry {
            memory_mb: 18.0,
            active_wallpapers: 0,
            is_fullscreen_app: false,
            on_battery: false,
            engine_version: env!("CARGO_PKG_VERSION").to_string(),
            desktop_attached: false,
        },
        desktop_attached: false,
        active_rect,
    }));

    // 1. Create Native Windows System Tray
    let tray_handles = tray::create_tray().ok();

    let data_root = library::app_data_root();

    // 2. Create Frameless AetherEngine Studio Window FIRST so the UI appears immediately
    let app_window_icon = WindowIcon::from_rgba(APP_ICON_RGBA_64.to_vec(), 64, 64).ok();
    let studio_window = WindowBuilder::new()
        .with_title("AetherEngine")
        .with_window_icon(app_window_icon)
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1240.0, 780.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .with_visible(!start_minimized)
        .build(&event_loop)
        .expect("Failed to create AetherEngine Studio window");

    let studio_hwnd = studio_window.hwnd();
    desktop::apply_dark_titlebar(studio_hwnd);

    let mut studio_web_ctx = WebContext::new(Some(data_root.join("wv2_studio")));
    let wp_root_for_ui = wp_root.clone();
    let ipc_proxy = proxy.clone();

    let studio_webview = WebViewBuilder::with_web_context(&mut studio_web_ctx)
        .with_custom_protocol("aether".into(), move |_id, req| {
            protocol::handle_protocol_request(req, &wp_root_for_ui)
        })
        .with_background_color((9, 9, 11, 255))
        .with_ipc_handler(move |msg| {
            let _ = ipc_proxy.send_event(UserEvent::IpcRequest(msg.body().to_string()));
        })
        .with_url("http://aether.localhost/")
        .build(&studio_window)
        .expect("Failed to create Studio WebView2");

    // 3. Create Desktop Wallpaper Host Window as a normal top-level window FIRST,
    //    initialize WebView2 (avoids cross-process SetParent/WorkerW COM deadlock!),
    //    and THEN attach it behind desktop icons via Progman/WorkerW.
    let wallpaper_window = WindowBuilder::new()
        .with_title("AetherEngine Wallpaper Surface")
        .with_inner_size(PhysicalSize::new(
            active_rect.2.max(640) as u32,
            active_rect.3.max(360) as u32,
        ))
        .with_decorations(false)
        .with_resizable(false)
        .with_visible(false)
        .build(&event_loop)
        .expect("Failed to create wallpaper host window");

    let wallpaper_hwnd = wallpaper_window.hwnd();

    let mut wp_web_ctx = WebContext::new(Some(data_root.join("wv2_wallpaper")));
    let wp_root_for_wp = wp_root.clone();
    let initial_wp_url = playback
        .wallpaper_id
        .as_deref()
        .map(|id| build_player_url(id, &playback))
        .unwrap_or_else(|| "about:blank".to_string());

    let wallpaper_webview = WebViewBuilder::with_web_context(&mut wp_web_ctx)
        .with_custom_protocol("aether".into(), move |_id, req| {
            protocol::handle_protocol_request(req, &wp_root_for_wp)
        })
        .with_background_color((0, 0, 0, 255))
        .with_autoplay(true)
        .with_url(&initial_wp_url)
        .build(&wallpaper_window)
        .expect("Failed to create wallpaper WebView2");

    let (attached, cw, ch) = desktop::attach_wallpaper_to_desktop(
        wallpaper_hwnd,
        active_rect.0,
        active_rect.1,
        active_rect.2,
        active_rect.3,
    );
    let _ = wallpaper_webview.set_bounds(Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: PhysicalSize::new(cw, ch).into(),
    });
    {
        let mut st = state.lock().unwrap();
        st.desktop_attached = attached;
        st.telemetry.desktop_attached = attached;
        if playback.wallpaper_id.is_some() {
            st.telemetry.active_wallpapers = 1;
        }
    }

    if !start_minimized {
        studio_window.set_visible(true);
        studio_window.set_focus();
    }

    // 4. Spawn ultra-low-overhead background timers (System auto-pause monitor, tray poller, smooth cursor forwarding)
    spawn_background_tickers(proxy.clone());

    let mut sys_monitor = SystemMonitor::new();
    let mut last_cursor = (-1.0f32, -1.0f32);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if window_id == studio_window.id() => {
                let minimize_to_tray = state.lock().unwrap().settings.minimize_to_tray;
                if minimize_to_tray && tray_handles.is_some() {
                    studio_window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }

            Event::UserEvent(UserEvent::TrayPoll) => {
                if let Some(ref th) = tray_handles {
                    if tray::poll_tray_double_click() {
                        studio_window.set_visible(true);
                        studio_window.set_focus();
                    }
                    while let Some(menu_id) = tray::poll_menu_event() {
                        if menu_id == th.open_id {
                            studio_window.set_visible(true);
                            studio_window.set_focus();
                        } else if menu_id == th.toggle_pause_id {
                            toggle_manual_pause(&state, &wallpaper_webview, &studio_webview);
                        } else if menu_id == th.toggle_mute_id {
                            toggle_mute(&state, &wallpaper_webview, &studio_webview);
                        } else if menu_id == th.next_wallpaper_id {
                            cycle_next_wallpaper(
                                &wp_root,
                                &state,
                                &wallpaper_webview,
                                &studio_webview,
                            );
                        } else if menu_id == th.quit_id {
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                }
            }

            Event::UserEvent(UserEvent::TickSystem) => {
                let mem = sys_monitor.memory_mb();
                let is_fs = sys_monitor.is_fullscreen_active(studio_hwnd);
                let on_bat = sys_monitor.is_on_battery();
                let studio_focused = sys_monitor.is_studio_foreground(studio_hwnd);

                let (should_pause, reason, changed_pause, eff_muted, vol, changed_mute, telemetry_snapshot) = {
                    let mut st = state.lock().unwrap();
                    st.telemetry.memory_mb = (mem * 10.0).round() / 10.0;
                    st.telemetry.is_fullscreen_app = is_fs;
                    st.telemetry.on_battery = on_bat;

                    let (auto_pause, auto_reason) = if st.settings.auto_pause_fullscreen && is_fs {
                        (true, Some("fullscreen".to_string()))
                    } else if st.settings.auto_pause_battery && on_bat {
                        (true, Some("battery".to_string()))
                    } else {
                        (false, None)
                    };

                    let prev_effective = st.playback.paused_manual || st.playback.paused_auto;
                    let prev_reason = st.playback.pause_reason.clone();
                    st.playback.paused_auto = auto_pause;
                    st.playback.pause_reason = if st.playback.paused_manual {
                        Some("manual".to_string())
                    } else {
                        auto_reason
                    };
                    let new_effective = st.playback.paused_manual || st.playback.paused_auto;
                    let changed_pause = prev_effective != new_effective || prev_reason != st.playback.pause_reason;

                    let auto_mute = st.settings.mute_on_focus_loss && !studio_focused && is_fs;
                    let eff_muted = st.playback.muted || auto_mute;
                    let vol = st.playback.volume;

                    (
                        new_effective,
                        st.playback.pause_reason.clone(),
                        changed_pause,
                        eff_muted,
                        vol,
                        auto_mute,
                        (st.telemetry.clone(), st.playback.clone()),
                    )
                };

                if changed_pause {
                    let _ = wallpaper_webview.evaluate_script(&format!(
                        "window.__aetherSetPaused && window.__aetherSetPaused({});",
                        should_pause
                    ));
                }
                if changed_mute {
                    let _ = wallpaper_webview.evaluate_script(&format!(
                        "window.__aetherSetVolume && window.__aetherSetVolume({}, {});",
                        vol, eff_muted
                    ));
                }
                let _ = reason;
                push_event(
                    &studio_webview,
                    "telemetry",
                    json!({
                        "telemetry": telemetry_snapshot.0,
                        "playback": telemetry_snapshot.1
                    }),
                );
            }

            Event::UserEvent(UserEvent::TickMouse) => {
                let (interactive, active, paused, rect) = {
                    let st = state.lock().unwrap();
                    (
                        st.settings.interactive_mouse,
                        st.playback.wallpaper_id.is_some(),
                        st.playback.paused_manual || st.playback.paused_auto,
                        st.active_rect,
                    )
                };
                if interactive && active && !paused {
                    if let Some((nx, ny)) = desktop::get_cursor_normalized(rect) {
                        if (nx - last_cursor.0).abs() > 0.002 || (ny - last_cursor.1).abs() > 0.002
                        {
                            last_cursor = (nx, ny);
                            let _ = wallpaper_webview.evaluate_script(&format!(
                                "window.__aetherSetMouse && window.__aetherSetMouse({nx:.4},{ny:.4});"
                            ));
                        }
                    }
                }
            }

            Event::UserEvent(UserEvent::WindowDrag) => {
                let _ = studio_window.drag_window();
            }

            Event::UserEvent(UserEvent::WindowMinimize) => {
                studio_window.set_minimized(true);
            }

            Event::UserEvent(UserEvent::WindowToggleMaximize) => {
                studio_window.set_maximized(!studio_window.is_maximized());
            }

            Event::UserEvent(UserEvent::WindowClose) => {
                let minimize_to_tray = state.lock().unwrap().settings.minimize_to_tray;
                if minimize_to_tray && tray_handles.is_some() {
                    studio_window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }

            Event::UserEvent(UserEvent::IpcReply {
                id,
                ok,
                data,
                error,
            }) => {
                send_ipc_reply(&studio_webview, id, ok, data, error);
            }

            Event::UserEvent(UserEvent::IpcRequest(raw)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                    return;
                };
                handle_ipc(
                    msg,
                    &wp_root,
                    &state,
                    wallpaper_hwnd,
                    &wallpaper_webview,
                    &studio_webview,
                    &proxy,
                );
            }

            _ => {}
        }
    });
}

fn spawn_background_tickers(proxy: EventLoopProxy<UserEvent>) {
    // 1. System monitor every 600ms (fullscreen game & battery detection + RAM telemetry)
    let p1 = proxy.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(600));
        if p1.send_event(UserEvent::TickSystem).is_err() {
            break;
        }
    });

    // 2. Smooth desktop cursor tracking (~30Hz, only dispatches JS when cursor actually moved)
    let p2 = proxy.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(33));
        if p2.send_event(UserEvent::TickMouse).is_err() {
            break;
        }
    });

    // 3. Tray event poll (~100ms)
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(100));
        if proxy.send_event(UserEvent::TrayPoll).is_err() {
            break;
        }
    });
}

fn handle_ipc(
    msg: IpcMessage,
    wp_root: &PathBuf,
    state: &Arc<Mutex<SharedState>>,
    wallpaper_hwnd: isize,
    wallpaper_webview: &WebView,
    studio_webview: &WebView,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let id = msg.id;
    let payload = msg.payload;

    match msg.action.as_str() {
        "get_snapshot" => {
            let wallpapers = library::list_wallpapers(wp_root);
            let monitors = desktop::enumerate_monitors();
            let snapshot = {
                let mut st = state.lock().unwrap();
                st.monitors = monitors.clone();
                AppSnapshot {
                    wallpapers,
                    monitors,
                    playback: st.playback.clone(),
                    settings: st.settings.clone(),
                    telemetry: st.telemetry.clone(),
                }
            };
            send_ipc_reply(
                studio_webview,
                id,
                true,
                serde_json::to_value(snapshot).unwrap_or(Value::Null),
                None,
            );
        }

        "apply_wallpaper" => {
            let wp_id = payload
                .get("wallpaper_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let monitor_target = payload
                .get("monitor_target")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            if wp_id.is_empty() {
                send_ipc_reply(
                    studio_webview,
                    id,
                    false,
                    Value::Null,
                    Some("Missing wallpaper_id".to_string()),
                );
                return;
            }

            let (url, rect, playback_clone) = {
                let mut st = state.lock().unwrap();
                if let Some(mt) = monitor_target {
                    st.playback.monitor_target = mt.clone();
                    st.settings.last_monitor_target = mt;
                }
                st.playback.wallpaper_id = Some(wp_id.clone());
                st.playback.paused_manual = false;
                st.playback.pause_reason = None;
                st.settings.last_wallpaper_id = Some(wp_id.clone());
                st.telemetry.active_wallpapers = 1;
                let rect = desktop::resolve_target_rect(&st.playback.monitor_target, &st.monitors);
                st.active_rect = rect;
                let _ = library::save_settings(&st.settings);
                let url = build_player_url(&wp_id, &st.playback);
                (url, rect, st.playback.clone())
            };

            let (cw, ch) = desktop::reposition_wallpaper(wallpaper_hwnd, rect.0, rect.1, rect.2, rect.3);
            let _ = wallpaper_webview.set_bounds(Rect {
                position: PhysicalPosition::new(0, 0).into(),
                size: PhysicalSize::new(cw, ch).into(),
            });
            let _ = wallpaper_webview.load_url(&url);

            send_ipc_reply(
                studio_webview,
                id,
                true,
                serde_json::to_value(playback_clone).unwrap_or(Value::Null),
                None,
            );
        }

        "stop_wallpaper" => {
            let playback_clone = {
                let mut st = state.lock().unwrap();
                st.playback.wallpaper_id = None;
                st.playback.paused_manual = false;
                st.telemetry.active_wallpapers = 0;
                st.settings.last_wallpaper_id = None;
                let _ = library::save_settings(&st.settings);
                st.playback.clone()
            };
            let _ = wallpaper_webview.load_url("about:blank");
            send_ipc_reply(
                studio_webview,
                id,
                true,
                serde_json::to_value(playback_clone).unwrap_or(Value::Null),
                None,
            );
        }

        "update_playback" => {
            let mut reload_rect = None;
            let (speed, vol, muted, fit, paused_eff, playback_clone) = {
                let mut st = state.lock().unwrap();
                if let Some(s) = payload.get("speed").and_then(|v| v.as_f64()) {
                    st.playback.speed = (s as f32).clamp(0.25, 2.5);
                }
                if let Some(v) = payload.get("volume").and_then(|v| v.as_f64()) {
                    st.playback.volume = (v as f32).clamp(0.0, 1.0);
                    if st.playback.volume > 0.01 {
                        st.playback.muted = false;
                    }
                }
                if let Some(m) = payload.get("muted").and_then(|v| v.as_bool()) {
                    st.playback.muted = m;
                }
                if let Some(p) = payload.get("paused_manual").and_then(|v| v.as_bool()) {
                    st.playback.paused_manual = p;
                    st.playback.pause_reason = if p {
                        Some("manual".to_string())
                    } else {
                        None
                    };
                }
                if let Some(f) = payload.get("fit_mode").and_then(|v| v.as_str()) {
                    st.playback.fit_mode = match f {
                        "contain" => FitMode::Contain,
                        "stretch" => FitMode::Stretch,
                        _ => FitMode::Cover,
                    };
                }
                if let Some(mt) = payload.get("monitor_target").and_then(|v| v.as_str()) {
                    st.playback.monitor_target = mt.to_string();
                    st.settings.last_monitor_target = mt.to_string();
                    let rect = desktop::resolve_target_rect(mt, &st.monitors);
                    st.active_rect = rect;
                    reload_rect = Some(rect);
                    let _ = library::save_settings(&st.settings);
                }

                (
                    st.playback.speed,
                    st.playback.volume,
                    st.playback.muted,
                    protocol::fit_mode_str(&st.playback.fit_mode),
                    st.playback.paused_manual || st.playback.paused_auto,
                    st.playback.clone(),
                )
            };

            if let Some(rect) = reload_rect {
                let (cw, ch) = desktop::reposition_wallpaper(wallpaper_hwnd, rect.0, rect.1, rect.2, rect.3);
                let _ = wallpaper_webview.set_bounds(Rect {
                    position: PhysicalPosition::new(0, 0).into(),
                    size: PhysicalSize::new(cw, ch).into(),
                });
            }
            let _ = wallpaper_webview.evaluate_script(&format!(
                "window.__aetherSetSpeed && window.__aetherSetSpeed({speed});\
                 window.__aetherSetVolume && window.__aetherSetVolume({vol}, {muted});\
                 window.__aetherSetFit && window.__aetherSetFit('{fit}');\
                 window.__aetherSetPaused && window.__aetherSetPaused({paused_eff});"
            ));

            send_ipc_reply(
                studio_webview,
                id,
                true,
                serde_json::to_value(playback_clone).unwrap_or(Value::Null),
                None,
            );
        }

        "update_settings" => {
            match serde_json::from_value::<AppSettings>(payload) {
                Ok(new_settings) => {
                    let _ = autostart::set_autostart(new_settings.start_with_windows);
                    {
                        let mut st = state.lock().unwrap();
                        st.settings = new_settings.clone();
                        let _ = library::save_settings(&st.settings);
                    }
                    send_ipc_reply(
                        studio_webview,
                        id,
                        true,
                        serde_json::to_value(new_settings).unwrap_or(Value::Null),
                        None,
                    );
                }
                Err(e) => {
                    send_ipc_reply(
                        studio_webview,
                        id,
                        false,
                        Value::Null,
                        Some(format!("Invalid settings: {e}")),
                    );
                }
            }
        }

        "pick_import_file" => {
            let root = wp_root.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                let picked = rfd::FileDialog::new()
                    .set_title("Import Wallpaper or .aether Package")
                    .add_filter(
                        "AetherEngine Supported",
                        &["aether", "mp4", "webm", "gif", "mkv", "mov", "html", "glsl", "frag"],
                    )
                    .pick_file();

                match picked {
                    Some(path) => match library::import_file(&root, &path) {
                        Ok(item) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: true,
                                data: serde_json::to_value(item).unwrap_or(Value::Null),
                                error: None,
                            });
                        }
                        Err(e) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: false,
                                data: Value::Null,
                                error: Some(e),
                            });
                        }
                    },
                    None => {
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: true,
                            data: json!({ "cancelled": true }),
                            error: None,
                        });
                    }
                }
            });
        }

        "pick_creator_media" => {
            let media_kind = payload
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("video")
                .to_string();
            let p = proxy.clone();
            thread::spawn(move || {
                let dialog = rfd::FileDialog::new().set_title("Select Source File");
                let picked = if media_kind == "html" {
                    dialog.add_filter("HTML Scene", &["html", "htm"]).pick_file()
                } else {
                    dialog
                        .add_filter("Video / Animation", &["mp4", "webm", "mkv", "mov", "gif"])
                        .pick_file()
                };

                match picked {
                    Some(path) => {
                        let abs = path.to_string_lossy().to_string();
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("media")
                            .to_string();
                        let preview_url = format!(
                            "http://aether.localhost/local-file?path={}",
                            urlencoding::encode(&abs)
                        );
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: true,
                            data: json!({
                                "path": abs,
                                "name": name,
                                "preview_url": preview_url
                            }),
                            error: None,
                        });
                    }
                    None => {
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: true,
                            data: json!({ "cancelled": true }),
                            error: None,
                        });
                    }
                }
            });
        }

        "create_wallpaper" => {
            let root = wp_root.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                match serde_json::from_value::<CreateWallpaperRequest>(payload) {
                    Ok(req) => match library::create_wallpaper(&root, req) {
                        Ok((item, exported_path)) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: true,
                                data: json!({
                                    "wallpaper": item,
                                    "exported_path": exported_path
                                }),
                                error: None,
                            });
                        }
                        Err(e) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: false,
                                data: Value::Null,
                                error: Some(e),
                            });
                        }
                    },
                    Err(e) => {
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: false,
                            data: Value::Null,
                            error: Some(format!("Invalid create payload: {e}")),
                        });
                    }
                }
            });
        }

        "export_wallpaper" => {
            let wp_id = payload
                .get("wallpaper_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let wp_name = payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("wallpaper")
                .to_string();
            let root = wp_root.clone();
            let p = proxy.clone();

            thread::spawn(move || {
                let safe_name: String = wp_name
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                    .collect();
                let target = rfd::FileDialog::new()
                    .set_title("Export Shareable .aether Package")
                    .set_file_name(format!("{safe_name}.aether"))
                    .add_filter("AetherEngine Package", &["aether"])
                    .save_file();

                match target {
                    Some(out_path) => {
                        let wp_dir = root.join(&wp_id);
                        match library::export_wallpaper_to_path(&wp_dir, &out_path) {
                            Ok(()) => {
                                let _ = p.send_event(UserEvent::IpcReply {
                                    id,
                                    ok: true,
                                    data: json!({ "path": out_path.to_string_lossy() }),
                                    error: None,
                                });
                            }
                            Err(e) => {
                                let _ = p.send_event(UserEvent::IpcReply {
                                    id,
                                    ok: false,
                                    data: Value::Null,
                                    error: Some(e),
                                });
                            }
                        }
                    }
                    None => {
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: true,
                            data: json!({ "cancelled": true }),
                            error: None,
                        });
                    }
                }
            });
        }

        "delete_wallpaper" => {
            let wp_id = payload
                .get("wallpaper_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            match library::delete_wallpaper(wp_root, &wp_id) {
                Ok(()) => {
                    let mut st = state.lock().unwrap();
                    if st.playback.wallpaper_id.as_deref() == Some(wp_id.as_str()) {
                        st.playback.wallpaper_id = None;
                        st.telemetry.active_wallpapers = 0;
                        let _ = wallpaper_webview.load_url("about:blank");
                    }
                    send_ipc_reply(studio_webview, id, true, json!({ "deleted": wp_id }), None);
                }
                Err(e) => {
                    send_ipc_reply(studio_webview, id, false, Value::Null, Some(e));
                }
            }
        }

        "fetch_workshop" => {
            let registry_url = state.lock().unwrap().settings.workshop_registry_url.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                let (catalog, is_live) = workshop::fetch_catalog(&registry_url);
                let _ = p.send_event(UserEvent::IpcReply {
                    id,
                    ok: true,
                    data: json!({
                        "catalog": catalog,
                        "is_live": is_live
                    }),
                    error: None,
                });
            });
        }

        "install_workshop_item" => {
            let root = wp_root.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                match serde_json::from_value::<WorkshopEntry>(payload) {
                    Ok(entry) => match workshop::install_workshop_entry(&root, &entry) {
                        Ok(item) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: true,
                                data: serde_json::to_value(item).unwrap_or(Value::Null),
                                error: None,
                            });
                        }
                        Err(e) => {
                            let _ = p.send_event(UserEvent::IpcReply {
                                id,
                                ok: false,
                                data: Value::Null,
                                error: Some(e),
                            });
                        }
                    },
                    Err(e) => {
                        let _ = p.send_event(UserEvent::IpcReply {
                            id,
                            ok: false,
                            data: Value::Null,
                            error: Some(format!("Invalid workshop item: {e}")),
                        });
                    }
                }
            });
        }

        "install_from_url" => {
            let url = payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let root = wp_root.clone();
            let p = proxy.clone();
            thread::spawn(move || match workshop::install_from_url(&root, &url, None) {
                Ok(item) => {
                    let _ = p.send_event(UserEvent::IpcReply {
                        id,
                        ok: true,
                        data: serde_json::to_value(item).unwrap_or(Value::Null),
                        error: None,
                    });
                }
                Err(e) => {
                    let _ = p.send_event(UserEvent::IpcReply {
                        id,
                        ok: false,
                        data: Value::Null,
                        error: Some(e),
                    });
                }
            });
        }

        "open_github_submission" => {
            let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("My Wallpaper").to_string();
            let author = payload.get("author").and_then(|v| v.as_str()).unwrap_or("Fameboyq").to_string();
            let wp_type = payload.get("type").and_then(|v| v.as_str()).unwrap_or("video").to_string();
            let desc = payload.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let wp_id = payload.get("wallpaper_id").and_then(|v| v.as_str()).map(|s| s.to_string());
            let tags: Vec<String> = payload
                .get("tags")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();

            let (repo, token) = {
                let st = state.lock().unwrap();
                (st.settings.github_repo.clone(), st.settings.github_token.clone())
            };

            let root = wp_root.clone();
            let p = proxy.clone();
            thread::spawn(move || {
                // Export package automatically if wallpaper_id is provided
                let exported_pkg = wp_id.and_then(|wid| {
                    let wp_dir = root.join(&wid);
                    if wp_dir.is_dir() {
                        let out = library::app_data_root().join("exports").join(format!("{wid}.aether"));
                        if library::export_wallpaper_to_path(&wp_dir, &out).is_ok() {
                            return Some(out);
                        }
                    }
                    None
                });

                // If user provided a GitHub token AND we have an exported .aether package -> direct 1-click upload via GitHub API!
                if !token.trim().is_empty() {
                    if let Some(ref pkg_path) = exported_pkg {
                        match workshop::publish_package_via_github_api(
                            &repo, &token, pkg_path, &name, &author, &wp_type, &tags, &desc,
                        ) {
                            Ok(issue_url) => {
                                let _ = open::that(&issue_url);
                                let _ = p.send_event(UserEvent::IpcReply {
                                    id,
                                    ok: true,
                                    data: json!({ "mode": "direct_api", "url": issue_url }),
                                    error: None,
                                });
                                return;
                            }
                            Err(e) => {
                                let _ = p.send_event(UserEvent::IpcReply {
                                    id,
                                    ok: false,
                                    data: Value::Null,
                                    error: Some(e),
                                });
                                return;
                            }
                        }
                    }
                }

                // Fallback: open exports folder + pre-filled GitHub Workshop Submission form in browser
                let url = workshop::build_github_submission_url(&repo, &name, &author, &wp_type, &tags, &desc, None);
                if exported_pkg.is_some() {
                    let _ = open::that(library::app_data_root().join("exports"));
                }
                let _ = open::that(&url);
                let _ = p.send_event(UserEvent::IpcReply {
                    id,
                    ok: true,
                    data: json!({ "mode": "browser", "url": url }),
                    error: None,
                });
            });
        }

        "open_folder" => {
            let target = if payload.get("kind").and_then(|v| v.as_str()) == Some("exports") {
                library::app_data_root().join("exports")
            } else {
                payload
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(PathBuf::from)
                    .unwrap_or_else(library::wallpapers_dir)
            };
            let _ = open::that(&target);
            send_ipc_reply(studio_webview, id, true, json!({ "opened": true }), None);
        }

        "win_drag" => {
            let _ = proxy.send_event(UserEvent::WindowDrag);
            send_ipc_reply(studio_webview, id, true, json!({}), None);
        }

        "win_minimize" => {
            let _ = proxy.send_event(UserEvent::WindowMinimize);
            send_ipc_reply(studio_webview, id, true, json!({}), None);
        }

        "win_toggle_max" => {
            let _ = proxy.send_event(UserEvent::WindowToggleMaximize);
            send_ipc_reply(studio_webview, id, true, json!({}), None);
        }

        "win_close" => {
            let _ = proxy.send_event(UserEvent::WindowClose);
            send_ipc_reply(studio_webview, id, true, json!({}), None);
        }

        "open_external_url" => {
            if let Some(url) = payload.get("url").and_then(|v| v.as_str()) {
                if url.starts_with("https://") || url.starts_with("http://") {
                    let _ = open::that(url);
                }
            }
            send_ipc_reply(studio_webview, id, true, json!({ "opened": true }), None);
        }

        _ => {
            send_ipc_reply(
                studio_webview,
                id,
                false,
                Value::Null,
                Some(format!("Unknown action: {}", msg.action)),
            );
        }
    }
}

fn toggle_manual_pause(
    state: &Arc<Mutex<SharedState>>,
    wallpaper_webview: &WebView,
    studio_webview: &WebView,
) {
    let (eff, playback_clone, telemetry_clone) = {
        let mut st = state.lock().unwrap();
        st.playback.paused_manual = !st.playback.paused_manual;
        st.playback.pause_reason = if st.playback.paused_manual {
            Some("manual".to_string())
        } else {
            None
        };
        let eff = st.playback.paused_manual || st.playback.paused_auto;
        (eff, st.playback.clone(), st.telemetry.clone())
    };
    let _ = wallpaper_webview.evaluate_script(&format!(
        "window.__aetherSetPaused && window.__aetherSetPaused({eff});"
    ));
    push_event(
        studio_webview,
        "telemetry",
        json!({ "telemetry": telemetry_clone, "playback": playback_clone }),
    );
}

fn toggle_mute(
    state: &Arc<Mutex<SharedState>>,
    wallpaper_webview: &WebView,
    studio_webview: &WebView,
) {
    let (vol, muted, playback_clone, telemetry_clone) = {
        let mut st = state.lock().unwrap();
        st.playback.muted = !st.playback.muted;
        if !st.playback.muted && st.playback.volume < 0.05 {
            st.playback.volume = 0.5;
        }
        (
            st.playback.volume,
            st.playback.muted,
            st.playback.clone(),
            st.telemetry.clone(),
        )
    };
    let _ = wallpaper_webview.evaluate_script(&format!(
        "window.__aetherSetVolume && window.__aetherSetVolume({vol}, {muted});"
    ));
    push_event(
        studio_webview,
        "telemetry",
        json!({ "telemetry": telemetry_clone, "playback": playback_clone }),
    );
}

fn cycle_next_wallpaper(
    wp_root: &PathBuf,
    state: &Arc<Mutex<SharedState>>,
    wallpaper_webview: &WebView,
    studio_webview: &WebView,
) {
    let list = library::list_wallpapers(wp_root);
    if list.is_empty() {
        return;
    }
    let (url, playback_clone, telemetry_clone) = {
        let mut st = state.lock().unwrap();
        let next_idx = st
            .playback
            .wallpaper_id
            .as_deref()
            .and_then(|cur| list.iter().position(|w| w.manifest.id == cur))
            .map(|i| (i + 1) % list.len())
            .unwrap_or(0);
        let next_id = list[next_idx].manifest.id.clone();
        st.playback.wallpaper_id = Some(next_id.clone());
        st.playback.paused_manual = false;
        st.settings.last_wallpaper_id = Some(next_id.clone());
        st.telemetry.active_wallpapers = 1;
        let _ = library::save_settings(&st.settings);
        let url = build_player_url(&next_id, &st.playback);
        (url, st.playback.clone(), st.telemetry.clone())
    };
    let _ = wallpaper_webview.load_url(&url);
    push_event(
        studio_webview,
        "telemetry",
        json!({ "telemetry": telemetry_clone, "playback": playback_clone }),
    );
}

fn build_player_url(wp_id: &str, pb: &ActivePlayback) -> String {
    format!(
        "http://aether.localhost/player?id={}&fit={}&speed={:.2}&volume={:.2}&muted={}",
        urlencoding::encode(wp_id),
        protocol::fit_mode_str(&pb.fit_mode),
        pb.speed,
        pb.volume,
        pb.muted
    )
}

fn send_ipc_reply(webview: &WebView, id: String, ok: bool, data: Value, error: Option<String>) {
    let payload = IpcResponsePayload {
        id,
        ok,
        data,
        error,
    };
    if let Ok(json_str) = serde_json::to_string(&payload) {
        let _ = webview.evaluate_script(&format!(
            "window.__aetherOnResponse && window.__aetherOnResponse({json_str});"
        ));
    }
}

fn push_event(webview: &WebView, event_name: &str, data: Value) {
    if let Ok(json_str) = serde_json::to_string(&json!({ "event": event_name, "data": data })) {
        let _ = webview.evaluate_script(&format!(
            "window.__aetherOnEvent && window.__aetherOnEvent({json_str});"
        ));
    }
}
