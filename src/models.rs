use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperType {
    Video,
    Html,
    Shader,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FitMode {
    Cover,
    Contain,
    Stretch,
}

impl Default for FitMode {
    fn default() -> Self {
        FitMode::Cover
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperManifest {
    pub id: String,
    pub name: String,
    pub author: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(rename = "type")]
    pub wallpaper_type: WallpaperType,
    pub entry: String,
    #[serde(default)]
    pub thumbnail: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_resolution")]
    pub resolution: String,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub file_size_bytes: u64,
    #[serde(default)]
    pub preview_accent: Option<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

fn default_resolution() -> String {
    "1920x1080".to_string()
}

fn default_fps() -> u32 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperItem {
    #[serde(flatten)]
    pub manifest: WallpaperManifest,
    pub dir_path: String,
    pub thumbnail_url: String,
    pub entry_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePlayback {
    pub wallpaper_id: Option<String>,
    pub monitor_target: String,
    pub speed: f32,
    pub volume: f32,
    pub fit_mode: FitMode,
    pub paused_manual: bool,
    pub paused_auto: bool,
    pub pause_reason: Option<String>,
    pub muted: bool,
}

impl Default for ActivePlayback {
    fn default() -> Self {
        Self {
            wallpaper_id: None,
            monitor_target: "primary".to_string(),
            speed: 1.0,
            volume: 0.0,
            fit_mode: FitMode::Cover,
            paused_manual: false,
            paused_auto: false,
            pause_reason: None,
            muted: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub auto_pause_fullscreen: bool,
    pub auto_pause_battery: bool,
    pub mute_on_focus_loss: bool,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub interactive_mouse: bool,
    pub fps_limit: u32,
    pub language: String,
    pub workshop_registry_url: String,
    #[serde(default)]
    pub last_wallpaper_id: Option<String>,
    #[serde(default = "default_monitor_target")]
    pub last_monitor_target: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_font")]
    pub font_family: String,
    #[serde(default = "default_github_repo")]
    pub github_repo: String,
    #[serde(default)]
    pub github_token: String,
}

fn default_monitor_target() -> String {
    "primary".to_string()
}

fn default_theme() -> String {
    "default-dark".to_string()
}

fn default_font() -> String {
    "system".to_string()
}

fn default_github_repo() -> String {
    "Fameboyq/AetherEngine".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_pause_fullscreen: true,
            auto_pause_battery: true,
            mute_on_focus_loss: true,
            start_with_windows: false,
            minimize_to_tray: true,
            interactive_mouse: true,
            fps_limit: 60,
            language: "ru".to_string(),
            workshop_registry_url:
                "https://raw.githubusercontent.com/Fameboyq/AetherEngine/main/workshop/catalog.json"
                    .to_string(),
            last_wallpaper_id: Some("builtin-aether-flow".to_string()),
            last_monitor_target: "primary".to_string(),
            theme: default_theme(),
            font_family: default_font(),
            github_repo: default_github_repo(),
            github_token: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineTelemetry {
    pub memory_mb: f64,
    pub active_wallpapers: usize,
    pub is_fullscreen_app: bool,
    pub on_battery: bool,
    pub engine_version: String,
    pub desktop_attached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopCatalog {
    pub version: u32,
    pub registry_name: String,
    pub updated_at: String,
    pub items: Vec<WorkshopEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    #[serde(rename = "type")]
    pub wallpaper_type: WallpaperType,
    pub tags: Vec<String>,
    pub resolution: String,
    pub fps: u32,
    pub size_mb: f32,
    pub downloads: u64,
    pub likes: u64,
    pub thumbnail_url: String,
    pub download_url: String,
    #[serde(default)]
    pub preview_accent: String,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub builtin_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWallpaperRequest {
    pub name: String,
    pub author: String,
    pub description: String,
    #[serde(rename = "type")]
    pub wallpaper_type: WallpaperType,
    pub tags: Vec<String>,
    pub source_file_path: Option<String>,
    pub shader_code: Option<String>,
    pub html_code: Option<String>,
    pub thumbnail_data_url: Option<String>,
    pub resolution: String,
    pub fps: u32,
    pub export_package: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub wallpapers: Vec<WallpaperItem>,
    pub monitors: Vec<MonitorInfo>,
    pub playback: ActivePlayback,
    pub settings: AppSettings,
    pub telemetry: EngineTelemetry,
}
