use base64::Engine as _;
use chrono::Utc;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::models::{
    AppSettings, CreateWallpaperRequest, WallpaperItem, WallpaperManifest, WallpaperType,
};

pub fn app_data_root() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let root = base.join("AetherEngine");
    let _ = fs::create_dir_all(root.join("wallpapers"));
    let _ = fs::create_dir_all(root.join("exports"));
    root
}

pub fn wallpapers_dir() -> PathBuf {
    let p = app_data_root().join("wallpapers");
    let _ = fs::create_dir_all(&p);
    p
}

pub fn settings_path() -> PathBuf {
    app_data_root().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&raw) {
            // Auto-migrate legacy FameGithub registry URLs to the live Fameboyq/AetherEngine repo
            let mut migrated = false;
            if parsed.workshop_registry_url.contains("FameGithub/AetherEngine") {
                parsed.workshop_registry_url = parsed
                    .workshop_registry_url
                    .replace("FameGithub/AetherEngine", "Fameboyq/AetherEngine");
                migrated = true;
            }
            if parsed.github_repo == "FameGithub/AetherEngine" || parsed.github_repo.is_empty() {
                parsed.github_repo = "Fameboyq/AetherEngine".to_string();
                migrated = true;
            }
            if migrated {
                let _ = save_settings(&parsed);
            }
            return parsed;
        }
    }
    let defaults = AppSettings::default();
    let _ = save_settings(&defaults);
    defaults
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(settings_path(), json).map_err(|e| e.to_string())
}

pub fn list_wallpapers(root: &Path) -> Vec<WallpaperItem> {
    let mut items = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return items;
    };

    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let manifest_path = dir.join("manifest.json");
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let Ok(mut manifest) = serde_json::from_str::<WallpaperManifest>(&raw) else {
            continue;
        };

        // Ensure accurate file size on disk
        if manifest.file_size_bytes == 0 {
            if let Ok(meta) = fs::metadata(dir.join(&manifest.entry)) {
                manifest.file_size_bytes = meta.len();
            }
        }

        let id = manifest.id.clone();
        let thumb_url = if manifest.thumbnail.is_empty() {
            String::new()
        } else {
            format!(
                "http://aether.localhost/wp/{}/{}",
                id,
                urlencoding::encode(&manifest.thumbnail)
            )
        };
        let entry_url = format!(
            "http://aether.localhost/wp/{}/{}",
            id,
            urlencoding::encode(&manifest.entry)
        );

        items.push(WallpaperItem {
            manifest,
            dir_path: dir.to_string_lossy().to_string(),
            thumbnail_url: thumb_url,
            entry_url,
        });
    }

    // Sort: user/imported wallpapers newest first, then built-ins alphabetically
    items.sort_by(|a, b| {
        a.manifest
            .builtin
            .cmp(&b.manifest.builtin)
            .then_with(|| b.manifest.created_at.cmp(&a.manifest.created_at))
            .then_with(|| a.manifest.name.cmp(&b.manifest.name))
    });

    items
}

pub fn delete_wallpaper(root: &Path, id: &str) -> Result<(), String> {
    if id.is_empty() || id.contains("..") || id.contains('/') || id.contains('\\') {
        return Err("Invalid wallpaper ID".to_string());
    }
    let dir = root.join(id);
    if !dir.exists() {
        return Err("Wallpaper not found".to_string());
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("Failed to delete wallpaper: {e}"))
}

/// Imports a `.aether` ZIP package, a video file (`.mp4`/`.webm`/`.gif`/`.mkv`), a `.glsl` shader, or an `.html` file.
pub fn import_file(root: &Path, file_path: &Path) -> Result<WallpaperItem, String> {
    if !file_path.is_file() {
        return Err("Selected file does not exist".to_string());
    }

    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    if ext == "aether" || ext == "zip" {
        return import_aether_package(root, file_path);
    }

    let stem = file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Wallpaper")
        .replace(['_', '-'], " ");
    let id = format!("user-{}", Uuid::new_v4().simple());
    let dest_dir = root.join(&id);
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;

    let (wp_type, entry_name, default_tags, accent) = match ext.as_str() {
        "mp4" | "webm" | "mkv" | "mov" | "m4v" | "gif" => (
            WallpaperType::Video,
            format!("media.{ext}"),
            vec!["Video".to_string(), "Custom".to_string()],
            "#38BDF8",
        ),
        "glsl" | "frag" => (
            WallpaperType::Shader,
            "shader.glsl".to_string(),
            vec!["Shader".to_string(), "Custom".to_string()],
            "#34D399",
        ),
        "html" | "htm" => (
            WallpaperType::Html,
            "index.html".to_string(),
            vec!["Interactive".to_string(), "HTML".to_string()],
            "#F59E0B",
        ),
        _ => {
            let _ = fs::remove_dir_all(&dest_dir);
            return Err(format!(
                "Unsupported file format '.{ext}'. Use .mp4, .webm, .gif, .html, .glsl or .aether"
            ));
        }
    };

    let dest_entry = dest_dir.join(&entry_name);
    fs::copy(file_path, &dest_entry).map_err(|e| format!("Failed to copy media file: {e}"))?;
    let file_size_bytes = fs::metadata(&dest_entry).map(|m| m.len()).unwrap_or(0);

    let thumb_svg = generate_fallback_thumb(&stem, accent, &ext.to_uppercase());
    fs::write(dest_dir.join("thumb.svg"), thumb_svg).map_err(|e| e.to_string())?;

    let manifest = WallpaperManifest {
        id: id.clone(),
        name: stem,
        author: "Local Import".to_string(),
        version: "1.0.0".to_string(),
        wallpaper_type: wp_type,
        entry: entry_name,
        thumbnail: "thumb.svg".to_string(),
        description: "Imported directly into AetherEngine.".to_string(),
        tags: default_tags,
        resolution: "Native".to_string(),
        fps: 60,
        builtin: false,
        created_at: Utc::now().format("%Y-%m-%d").to_string(),
        source_url: None,
        file_size_bytes,
        preview_accent: Some(accent.to_string()),
    };

    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dest_dir.join("manifest.json"), json).map_err(|e| e.to_string())?;

    load_single_item(root, &id)
}

/// Unpacks a `.aether` ZIP archive safely into the local wallpaper library.
pub fn import_aether_package(root: &Path, archive_path: &Path) -> Result<WallpaperItem, String> {
    let file = File::open(archive_path).map_err(|e| format!("Cannot open package: {e}"))?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("Invalid .aether package: {e}"))?;

    // Read manifest.json first
    let mut manifest: WallpaperManifest = {
        let mut mf = zip
            .by_name("manifest.json")
            .map_err(|_| "Package is missing manifest.json".to_string())?;
        let mut raw = String::new();
        mf.read_to_string(&mut raw).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("Invalid manifest.json: {e}"))?
    };

    // Sanitize ID to prevent path traversal
    let clean_id: String = manifest
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let final_id = if clean_id.is_empty() {
        format!("pkg-{}", Uuid::new_v4().simple())
    } else {
        clean_id
    };
    manifest.id = final_id.clone();
    manifest.builtin = false;

    let dest_dir = root.join(&final_id);
    if dest_dir.exists() {
        let _ = fs::remove_dir_all(&dest_dir);
    }
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(safe_rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out = File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
    }

    if manifest.file_size_bytes == 0 {
        manifest.file_size_bytes = fs::metadata(dest_dir.join(&manifest.entry))
            .map(|m| m.len())
            .unwrap_or(0);
    }

    let updated_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dest_dir.join("manifest.json"), updated_json).map_err(|e| e.to_string())?;

    load_single_item(root, &final_id)
}

/// Creates a brand-new wallpaper from Creator Studio and optionally exports a shareable `.aether` package.
pub fn create_wallpaper(
    root: &Path,
    req: CreateWallpaperRequest,
) -> Result<(WallpaperItem, Option<String>), String> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err("Wallpaper name cannot be empty".to_string());
    }
    let author = if req.author.trim().is_empty() {
        "Fame Github".to_string()
    } else {
        req.author.trim().to_string()
    };

    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let short = &Uuid::new_v4().simple().to_string()[..6];
    let id = if slug.is_empty() {
        format!("wall-{short}")
    } else {
        format!("{slug}-{short}")
    };

    let dest_dir = root.join(&id);
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;

    let (entry_name, accent) = match req.wallpaper_type {
        WallpaperType::Video => {
            let src = req
                .source_file_path
                .as_deref()
                .ok_or_else(|| "Please choose a video file (.mp4 / .webm / .gif)".to_string())?;
            let src_path = Path::new(src);
            if !src_path.is_file() {
                let _ = fs::remove_dir_all(&dest_dir);
                return Err("Selected video file no longer exists".to_string());
            }
            let ext = src_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_else(|| "mp4".to_string());
            let entry = format!("video.{ext}");
            fs::copy(src_path, dest_dir.join(&entry))
                .map_err(|e| format!("Failed to copy video: {e}"))?;
            (entry, "#38BDF8")
        }
        WallpaperType::Shader => {
            let code = req
                .shader_code
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "Shader GLSL code cannot be empty".to_string())?;
            fs::write(dest_dir.join("shader.glsl"), code).map_err(|e| e.to_string())?;
            ("shader.glsl".to_string(), "#34D399")
        }
        WallpaperType::Html => {
            let code = if let Some(src) = req.source_file_path.as_deref().filter(|s| !s.is_empty()) {
                fs::read_to_string(src).map_err(|e| format!("Cannot read HTML file: {e}"))?
            } else {
                req.html_code
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| "Provide HTML code or select an HTML file".to_string())?
            };
            fs::write(dest_dir.join("index.html"), code).map_err(|e| e.to_string())?;
            ("index.html".to_string(), "#F59E0B")
        }
    };

    // Save captured thumbnail (data:image/jpeg;base64,... or data:image/png;base64,...) or fallback SVG
    let thumb_name = if let Some(data_url) = req.thumbnail_data_url.as_deref().filter(|s| s.starts_with("data:image/")) {
        if let Some((meta, b64)) = data_url.split_once(',') {
            let ext = if meta.contains("jpeg") || meta.contains("jpg") {
                "jpg"
            } else {
                "png"
            };
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                let fname = format!("thumb.{ext}");
                let _ = fs::write(dest_dir.join(&fname), bytes);
                fname
            } else {
                let svg = generate_fallback_thumb(name, accent, "AETHER");
                let _ = fs::write(dest_dir.join("thumb.svg"), svg);
                "thumb.svg".to_string()
            }
        } else {
            let svg = generate_fallback_thumb(name, accent, "AETHER");
            let _ = fs::write(dest_dir.join("thumb.svg"), svg);
            "thumb.svg".to_string()
        }
    } else {
        let badge = match req.wallpaper_type {
            WallpaperType::Video => "VIDEO",
            WallpaperType::Shader => "GLSL",
            WallpaperType::Html => "HTML",
        };
        let svg = generate_fallback_thumb(name, accent, badge);
        let _ = fs::write(dest_dir.join("thumb.svg"), svg);
        "thumb.svg".to_string()
    };

    let file_size_bytes = fs::metadata(dest_dir.join(&entry_name))
        .map(|m| m.len())
        .unwrap_or(0);

    let tags: Vec<String> = req
        .tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    let manifest = WallpaperManifest {
        id: id.clone(),
        name: name.to_string(),
        author,
        version: "1.0.0".to_string(),
        wallpaper_type: req.wallpaper_type,
        entry: entry_name,
        thumbnail: thumb_name,
        description: req.description.trim().to_string(),
        tags,
        resolution: if req.resolution.trim().is_empty() {
            "1920x1080".to_string()
        } else {
            req.resolution
        },
        fps: req.fps.max(15),
        builtin: false,
        created_at: Utc::now().format("%Y-%m-%d").to_string(),
        source_url: None,
        file_size_bytes,
        preview_accent: Some(accent.to_string()),
    };

    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dest_dir.join("manifest.json"), json).map_err(|e| e.to_string())?;

    let item = load_single_item(root, &id)?;

    let exported_path = if req.export_package {
        let export_file = app_data_root().join("exports").join(format!("{id}.aether"));
        export_wallpaper_to_path(&dest_dir, &export_file)?;
        Some(export_file.to_string_lossy().to_string())
    } else {
        None
    };

    Ok((item, exported_path))
}

/// Packs any wallpaper directory into a portable `.aether` ZIP file ready to share or upload to the Workshop.
pub fn export_wallpaper_to_path(wp_dir: &Path, output_file: &Path) -> Result<(), String> {
    if !wp_dir.is_dir() {
        return Err("Wallpaper directory not found".to_string());
    }
    if let Some(parent) = output_file.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let file = File::create(output_file).map_err(|e| format!("Cannot create export file: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    add_dir_to_zip(&mut zip, wp_dir, wp_dir, options)?;
    zip.finish().map_err(|e| format!("Failed to finalize .aether package: {e}"))?;
    Ok(())
}

fn add_dir_to_zip(
    zip: &mut ZipWriter<File>,
    root: &Path,
    current: &Path,
    options: SimpleFileOptions,
) -> Result<(), String> {
    for entry in fs::read_dir(current).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");

        if path.is_dir() {
            add_dir_to_zip(zip, root, &path, options)?;
        } else {
            zip.start_file(rel, options).map_err(|e| e.to_string())?;
            let mut f = File::open(&path).map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            zip.write_all(&buf).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn load_single_item(root: &Path, id: &str) -> Result<WallpaperItem, String> {
    list_wallpapers(root)
        .into_iter()
        .find(|w| w.manifest.id == id)
        .ok_or_else(|| "Wallpaper saved but could not be loaded".to_string())
}

fn generate_fallback_thumb(title: &str, accent: &str, badge: &str) -> String {
    let escaped = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
<defs>
  <radialGradient id="g" cx="30%" cy="35%" r="75%">
    <stop offset="0%" stop-color="{accent}" stop-opacity="0.34"/>
    <stop offset="100%" stop-color="#0B0E14"/>
  </radialGradient>
</defs>
<rect width="640" height="360" fill="#0B0E14"/>
<rect width="640" height="360" fill="url(#g)"/>
<rect x="36" y="34" width="76" height="26" rx="6" fill="#141821" stroke="{accent}" stroke-opacity="0.45"/>
<text x="74" y="51" text-anchor="middle" fill="{accent}" font-family="Cascadia Code,monospace" font-size="12" font-weight="600">{badge}</text>
<text x="36" y="308" fill="#F3F5F8" font-family="Segoe UI,sans-serif" font-size="24" font-weight="600">{escaped}</text>
</svg>"##
    )
}
