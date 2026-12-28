use chrono::Utc;
use reqwest::blocking::Client;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

use crate::library;
use crate::models::{WallpaperItem, WallpaperManifest, WallpaperType, WorkshopCatalog, WorkshopEntry};

const BUNDLED_CATALOG_JSON: &str = include_str!("../workshop/catalog.json");

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("AetherEngine/0.1.0 (Windows; Rust)")
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

/// Fetches the live community Workshop catalog from the configured GitHub registry URL.
/// Gracefully falls back to the bundled community showcase if offline or the remote registry is not live yet.
pub fn fetch_catalog(registry_url: &str) -> (WorkshopCatalog, bool) {
    if !registry_url.trim().is_empty() && registry_url.starts_with("http") {
        if let Ok(client) = http_client() {
            if let Ok(resp) = client.get(registry_url).send() {
                if resp.status().is_success() {
                    if let Ok(catalog) = resp.json::<WorkshopCatalog>() {
                        return (catalog, true);
                    }
                }
            }
        }
    }

    let fallback: WorkshopCatalog =
        serde_json::from_str(BUNDLED_CATALOG_JSON).unwrap_or_else(|_| WorkshopCatalog {
            version: 1,
            registry_name: "AetherEngine Community Workshop".to_string(),
            updated_at: Utc::now().format("%Y-%m-%d").to_string(),
            items: vec![],
        });

    (fallback, false)
}

/// Installs a Workshop entry:
/// - If it points to a live remote `.aether` / `.mp4` / `.webm` URL, downloads and installs it.
/// - If it is a community curated shader/HTML preset bundled in the catalog, synthesizes and installs it instantly.
pub fn install_workshop_entry(
    wallpapers_root: &Path,
    entry: &WorkshopEntry,
) -> Result<WallpaperItem, String> {
    // Check if entry maps to an instant community preset shader/scene (works even offline!)
    if let Some(preset_key) = entry.builtin_ref.as_deref() {
        return install_community_preset(wallpapers_root, entry, preset_key);
    }

    install_from_url(wallpapers_root, &entry.download_url, Some(entry))
}

/// Downloads and installs any direct `.aether`, `.mp4`, `.webm`, `.gif`, `.glsl`, or `.html` URL.
pub fn install_from_url(
    wallpapers_root: &Path,
    url: &str,
    meta: Option<&WorkshopEntry>,
) -> Result<WallpaperItem, String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("URL must start with https:// or http://".to_string());
    }

    let client = Client::builder()
        .user_agent("AetherEngine/0.1.0 (Windows; Rust)")
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(trimmed)
        .send()
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Server returned HTTP {}", resp.status().as_u16()));
    }

    let url_path = trimmed.split('?').next().unwrap_or(trimmed);
    let ext = Path::new(url_path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .filter(|e| matches!(e.as_str(), "aether" | "zip" | "mp4" | "webm" | "gif" | "html" | "glsl"))
        .unwrap_or_else(|| "aether".to_string());

    let temp_file = std::env::temp_dir().join(format!("aether_dl_{}.{ext}", Uuid::new_v4().simple()));
    {
        let mut out = fs::File::create(&temp_file).map_err(|e| e.to_string())?;
        let bytes = resp.bytes().map_err(|e| format!("Read stream failed: {e}"))?;
        out.write_all(&bytes).map_err(|e| e.to_string())?;
    }

    let result = library::import_file(wallpapers_root, &temp_file);
    let _ = fs::remove_file(&temp_file);

    let mut item = result?;

    // Apply Workshop metadata if provided
    if let Some(m) = meta {
        let dir = Path::new(&item.dir_path);
        item.manifest.name = m.name.clone();
        item.manifest.author = m.author.clone();
        item.manifest.description = m.description.clone();
        item.manifest.tags = m.tags.clone();
        item.manifest.resolution = m.resolution.clone();
        item.manifest.fps = m.fps;
        item.manifest.source_url = Some(trimmed.to_string());
        if let Ok(json) = serde_json::to_string_pretty(&item.manifest) {
            let _ = fs::write(dir.join("manifest.json"), json);
        }
    }

    Ok(item)
}

/// Installs curated community shaders/scenes from the Workshop instantly so users can test 1-click Workshop installs even offline.
fn install_community_preset(
    wallpapers_root: &Path,
    entry: &WorkshopEntry,
    preset_key: &str,
) -> Result<WallpaperItem, String> {
    let clean_id: String = entry
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let dir = wallpapers_root.join(&clean_id);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let (wp_type, entry_file, content, thumb_svg) = match preset_key {
        "preset-neon-horizon" => (
            WallpaperType::Shader,
            "shader.glsl",
            PRESET_NEON_HORIZON,
            PRESET_THUMB_HORIZON,
        ),
        "preset-matrix-pulse" => (
            WallpaperType::Html,
            "index.html",
            PRESET_MATRIX_PULSE,
            PRESET_THUMB_MATRIX,
        ),
        "preset-arctic-waves" => (
            WallpaperType::Shader,
            "shader.glsl",
            PRESET_ARCTIC_WAVES,
            PRESET_THUMB_ARCTIC,
        ),
        _ => (
            WallpaperType::Shader,
            "shader.glsl",
            PRESET_MONO_TOPO,
            PRESET_THUMB_TOPO,
        ),
    };

    fs::write(dir.join(entry_file), content).map_err(|e| e.to_string())?;
    fs::write(dir.join("thumb.svg"), thumb_svg).map_err(|e| e.to_string())?;

    let manifest = WallpaperManifest {
        id: clean_id.clone(),
        name: entry.name.clone(),
        author: entry.author.clone(),
        version: "1.0.0".to_string(),
        wallpaper_type: wp_type,
        entry: entry_file.to_string(),
        thumbnail: "thumb.svg".to_string(),
        description: entry.description.clone(),
        tags: entry.tags.clone(),
        resolution: entry.resolution.clone(),
        fps: entry.fps,
        builtin: false,
        created_at: Utc::now().format("%Y-%m-%d").to_string(),
        source_url: Some(entry.download_url.clone()),
        file_size_bytes: content.len() as u64,
        preview_accent: Some(entry.preview_accent.clone()),
    };

    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dir.join("manifest.json"), json).map_err(|e| e.to_string())?;

    library::list_wallpapers(wallpapers_root)
        .into_iter()
        .find(|w| w.manifest.id == clean_id)
        .ok_or_else(|| "Installed wallpaper could not be loaded".to_string())
}

/// Builds a pre-filled GitHub Workshop Submission URL so creators can share their `.aether` package in 1 click.
pub fn build_github_submission_url(
    repo: &str,
    name: &str,
    author: &str,
    wp_type: &str,
    tags: &[String],
    desc: &str,
    download_url: Option<&str>,
) -> String {
    let clean_repo = if repo.trim().is_empty() {
        "Fameboyq/AetherEngine"
    } else {
        repo.trim()
    };
    let title = format!("[Workshop] {} by {}", name, author);
    let tags_csv = tags.join(", ");
    let dl_line = match download_url {
        Some(u) if !u.is_empty() => format!("- **Download URL:** {u}\n"),
        _ => "<!-- Drag & drop your exported .aether file here or paste a direct link -->\n".to_string(),
    };
    let body = format!(
        "### Wallpaper Submission\n\n- **Name:** {name}\n- **Author:** {author}\n- **Type:** {wp_type}\n- **Tags:** {tags_csv}\n- **Description:** {desc}\n\n### Package\n{dl_line}"
    );
    format!(
        "https://github.com/{clean_repo}/issues/new?template=workshop_submission.yml&title={}&body={}",
        urlencoding::encode(&title),
        urlencoding::encode(&body)
    )
}

/// Directly publishes a `.aether` package to GitHub Releases & creates a Workshop submission issue using a user's GitHub token.
pub fn publish_package_via_github_api(
    repo: &str,
    token: &str,
    package_path: &Path,
    name: &str,
    author: &str,
    wp_type: &str,
    tags: &[String],
    desc: &str,
) -> Result<String, String> {
    let clean_repo = if repo.trim().is_empty() {
        "Fameboyq/AetherEngine"
    } else {
        repo.trim()
    };
    let token = token.trim();
    if token.is_empty() {
        return Err("GitHub token is empty".to_string());
    }
    if !package_path.is_file() {
        return Err("Exported .aether package file not found".to_string());
    }

    let client = Client::builder()
        .user_agent("AetherEngine/0.1.0")
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;

    let file_name = package_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wallpaper.aether");
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let tag = format!("ws-{}-{}", if slug.is_empty() { "pack" } else { &slug }, &Uuid::new_v4().simple().to_string()[..6]);

    // 1. Create a lightweight Workshop release to host the .aether asset
    let rel_resp = client
        .post(format!("https://api.github.com/repos/{clean_repo}/releases"))
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .json(&serde_json::json!({
            "tag_name": tag,
            "name": format!("Workshop: {name}"),
            "body": format!("Community wallpaper **{name}** by **{author}**.\n\n{desc}"),
            "draft": false,
            "prerelease": false
        }))
        .send()
        .map_err(|e| format!("GitHub Release request failed: {e}"))?;

    if !rel_resp.status().is_success() {
        let code = rel_resp.status().as_u16();
        let text = rel_resp.text().unwrap_or_default();
        return Err(format!("GitHub API error ({code}): {text}"));
    }

    let rel_json: serde_json::Value = rel_resp.json().map_err(|e| e.to_string())?;
    let upload_tmpl = rel_json
        .get("upload_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "GitHub response missing upload_url".to_string())?;
    let upload_base = upload_tmpl.split('{').next().unwrap_or(upload_tmpl);
    let upload_url = format!("{upload_base}?name={}", urlencoding::encode(file_name));

    // 2. Upload the .aether binary asset
    let bytes = fs::read(package_path).map_err(|e| e.to_string())?;
    let asset_resp = client
        .post(&upload_url)
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .header("Content-Type", "application/zip")
        .body(bytes)
        .send()
        .map_err(|e| format!("Asset upload failed: {e}"))?;

    if !asset_resp.status().is_success() {
        return Err(format!("Asset upload HTTP {}", asset_resp.status().as_u16()));
    }
    let asset_json: serde_json::Value = asset_resp.json().map_err(|e| e.to_string())?;
    let download_url = asset_json
        .get("browser_download_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // 3. Create the Workshop submission Issue referencing the uploaded .aether URL
    let issue_resp = client
        .post(format!("https://api.github.com/repos/{clean_repo}/issues"))
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .json(&serde_json::json!({
            "title": format!("[Workshop] {name} by {author}"),
            "body": format!(
                "### Wallpaper Submission\n\n- **Name:** {name}\n- **Author:** {author}\n- **Type:** {wp_type}\n- **Tags:** {}\n- **Description:** {desc}\n- **Download URL:** {download_url}\n",
                tags.join(", ")
            )
        }))
        .send()
        .map_err(|e| format!("Issue creation failed: {e}"))?;

    let issue_url = if issue_resp.status().is_success() {
        issue_resp
            .json::<serde_json::Value>()
            .ok()
            .and_then(|v| v.get("html_url").and_then(|u| u.as_str()).map(|s| s.to_string()))
            .unwrap_or(download_url)
    } else {
        download_url
    };

    Ok(issue_url)
}

const PRESET_NEON_HORIZON: &str = r#"
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    vec2 m = (iMouse.xy - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime * 0.6;
    vec3 sky = mix(vec3(0.025, 0.04, 0.08), vec3(0.11, 0.06, 0.09), smoothstep(-0.1, 0.6, uv.y));

    // Distant solar disc
    vec2 sunPos = vec2(m.x * 0.12, 0.14);
    float dSun = length(uv - sunPos);
    float sun = smoothstep(0.185, 0.175, dSun);
    float stripes = smoothstep(0.35, 0.55, sin(uv.y * 120.0 - t * 2.5));
    vec3 sunCol = mix(vec3(0.98, 0.42, 0.16), vec3(0.99, 0.82, 0.35), clamp((uv.y - 0.0) * 3.0, 0.0, 1.0));
    vec3 col = sky + sunCol * sun * mix(1.0, stripes, smoothstep(0.16, -0.02, uv.y));
    col += vec3(0.95, 0.45, 0.18) * exp(-dSun * 4.5) * 0.35;

    // Perspective synth grid
    if (uv.y < 0.0) {
        float z = -0.25 / (uv.y - 0.002);
        vec2 grid = vec2(uv.x * z * 0.8, z + t * 2.2);
        vec2 g = abs(fract(grid - 0.5) - 0.5) / fwidth(grid);
        float line = 1.0 - min(min(g.x, g.y), 1.0);
        float fade = exp(-z * 0.085);
        col = mix(vec3(0.02, 0.03, 0.055), vec3(0.22, 0.76, 0.96), line * fade);
        col += vec3(0.95, 0.45, 0.18) * exp(uv.y * 12.0) * 0.28;
    }
    fragColor = vec4(col, 1.0);
}
"#;

const PRESET_ARCTIC_WAVES: &str = r#"
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    float t = iTime * 0.4;
    vec3 col = vec3(0.03, 0.05, 0.08);
    for (float i = 1.0; i <= 6.0; i += 1.0) {
        float y = 0.25 + i * 0.095 + 0.045 * sin(uv.x * (2.5 + i * 0.7) + t * (0.6 + i * 0.12) + i);
        float d = abs(uv.y - y);
        float glow = 0.0045 / (d + 0.003);
        vec3 tint = mix(vec3(0.12, 0.72, 0.95), vec3(0.18, 0.85, 0.62), i / 6.0);
        col += tint * glow * 0.16;
        if (uv.y < y) col = mix(col, vec3(0.02, 0.04 + i * 0.008, 0.07 + i * 0.01), 0.35);
    }
    fragColor = vec4(col, 1.0);
}
"#;

const PRESET_MONO_TOPO: &str = r#"
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p){
    vec2 i = floor(p), f = fract(p);
    f = f*f*(3.0-2.0*f);
    return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y);
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 p = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime * 0.08;
    float n = noise(p * 3.0 + t) * 0.6 + noise(p * 6.0 - t * 1.3) * 0.3 + noise(p * 12.0 + t * 0.5) * 0.1;
    float contour = abs(fract(n * 14.0) - 0.5);
    float line = smoothstep(0.055, 0.015, contour);
    vec3 col = mix(vec3(0.04, 0.045, 0.055), vec3(0.32, 0.42, 0.54), line * 0.55);
    col += vec3(0.22, 0.74, 0.97) * line * smoothstep(0.55, 0.85, n) * 0.45;
    fragColor = vec4(col, 1.0);
}
"#;

const PRESET_MATRIX_PULSE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;display:block;background:#05080A}
</style></head><body><canvas id="c"></canvas><script>
const c = document.getElementById('c'), ctx = c.getContext('2d');
const chars = '01ABCDEF<>{}[]/\\*+=-';
let w, h, cols, drops, fontSize = 15, last = performance.now();
function resize(){
  w = c.width = window.innerWidth; h = c.height = window.innerHeight;
  cols = Math.floor(w / fontSize);
  drops = Array.from({length: cols}, () => Math.random() * -40);
}
window.addEventListener('resize', resize); resize();
function draw(now){
  requestAnimationFrame(draw);
  if (window.__aetherPaused) { last = now; return; }
  const dt = Math.min((now - last)/1000, 0.1) * (window.__aetherSpeed || 1);
  if (dt < 0.035) return;
  last = now;
  ctx.fillStyle = 'rgba(5,8,10,0.14)';
  ctx.fillRect(0,0,w,h);
  ctx.font = fontSize + 'px "Cascadia Code", monospace';
  for (let i = 0; i < cols; i++){
    const ch = chars[Math.floor(Math.random() * chars.length)];
    const x = i * fontSize, y = drops[i] * fontSize;
    ctx.fillStyle = Math.random() > 0.94 ? '#E2F8F0' : '#34D399';
    ctx.fillText(ch, x, y);
    if (y > h && Math.random() > 0.975) drops[i] = 0;
    drops[i] += 0.75 * (window.__aetherSpeed || 1);
  }
}
requestAnimationFrame(draw);
</script></body></html>"#;

pub fn preset_thumbnail_svg(key: &str) -> &'static str {
    match key {
        "preset-neon-horizon" => PRESET_THUMB_HORIZON,
        "preset-matrix-pulse" => PRESET_THUMB_MATRIX,
        "preset-arctic-waves" => PRESET_THUMB_ARCTIC,
        _ => PRESET_THUMB_TOPO,
    }
}

const PRESET_THUMB_HORIZON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#09090D"/><stop offset="52%" stop-color="#1E1418"/><stop offset="100%" stop-color="#09090B"/></linearGradient><linearGradient id="sun" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#FDE68A"/><stop offset="55%" stop-color="#F97316"/><stop offset="100%" stop-color="#DC2626"/></linearGradient></defs><rect width="640" height="360" fill="url(#sky)"/><circle cx="320" cy="156" r="64" fill="url(#sun)"/><g fill="#191216"><rect x="240" y="160" width="160" height="5"/><rect x="240" y="172" width="160" height="6"/><rect x="240" y="186" width="160" height="8"/><rect x="240" y="202" width="160" height="10"/></g><rect y="200" width="640" height="160" fill="#09090C"/><g stroke="#E4E4E7" stroke-opacity="0.28" stroke-width="1"><line x1="0" y1="201" x2="640" y2="201" stroke-opacity="0.55"/><line x1="0" y1="216" x2="640" y2="216"/><line x1="0" y1="238" x2="640" y2="238"/><line x1="0" y1="268" x2="640" y2="268"/><line x1="0" y1="308" x2="640" y2="308"/><line x1="320" y1="200" x2="40" y2="360"/><line x1="320" y1="200" x2="155" y2="360"/><line x1="320" y1="200" x2="245" y2="360"/><line x1="320" y1="200" x2="320" y2="360"/><line x1="320" y1="200" x2="395" y2="360"/><line x1="320" y1="200" x2="485" y2="360"/><line x1="320" y1="200" x2="600" y2="360"/></g></svg>"##;
const PRESET_THUMB_ARCTIC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><radialGradient id="ag" cx="50%" cy="45%" r="65%"><stop offset="0%" stop-color="#38BDF8" stop-opacity="0.28"/><stop offset="100%" stop-color="#090A0D"/></radialGradient></defs><rect width="640" height="360" fill="#090A0D"/><rect width="640" height="360" fill="url(#ag)"/><path d="M-10 150 C140 90, 260 205, 420 140 C515 100, 585 135, 650 115" fill="none" stroke="#E0F2FE" stroke-width="2" stroke-opacity="0.72"/><path d="M-10 190 C150 130, 275 245, 440 175 C530 135, 590 170, 650 155" fill="none" stroke="#38BDF8" stroke-width="2" stroke-opacity="0.58"/><path d="M-10 232 C160 178, 285 275, 455 215 C540 185, 595 212, 650 198" fill="none" stroke="#34D399" stroke-width="1.8" stroke-opacity="0.45"/><path d="M-10 272 C170 230, 300 305, 465 255 C550 230, 600 250, 650 240" fill="none" stroke="#94A3B8" stroke-width="1.2" stroke-opacity="0.3"/></svg>"##;
const PRESET_THUMB_TOPO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#0A0A0C"/><g fill="none" stroke="#FFFFFF" stroke-width="1.15"><ellipse cx="245" cy="180" rx="220" ry="125" stroke-opacity="0.12"/><ellipse cx="245" cy="180" rx="178" ry="98" stroke-opacity="0.2"/><ellipse cx="245" cy="180" rx="136" ry="72" stroke-opacity="0.35"/><ellipse cx="245" cy="180" rx="94" ry="48" stroke-opacity="0.55"/><ellipse cx="245" cy="180" rx="52" ry="26" stroke-opacity="0.75"/><ellipse cx="460" cy="215" rx="155" ry="92" stroke-opacity="0.14"/><ellipse cx="460" cy="215" rx="112" ry="64" stroke-opacity="0.28"/><ellipse cx="460" cy="215" rx="68" ry="38" stroke-opacity="0.48"/></g></svg>"##;
const PRESET_THUMB_MATRIX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><radialGradient id="mg" cx="50%" cy="50%" r="60%"><stop offset="0%" stop-color="#10B981" stop-opacity="0.16"/><stop offset="100%" stop-color="#070908"/></radialGradient></defs><rect width="640" height="360" fill="#070908"/><rect width="640" height="360" fill="url(#mg)"/><g fill="#34D399" font-family="Cascadia Code,Consolas,monospace" font-size="13"><text x="48" y="64" fill-opacity="0.25">01 10 00 11 01 10</text><text x="48" y="96" fill-opacity="0.6">AETHER // 0x4F 60FPS</text><text x="48" y="128" fill-opacity="0.35">10 01 11 00 10 01</text><text x="270" y="156" fill-opacity="0.85" fill="#ECFDF5">fn main() -&gt; Live</text><text x="270" y="188" fill-opacity="0.55">01 11 01 00 11 10</text><text x="140" y="232" fill-opacity="0.4">RUST CORE :: WORKERW</text><text x="395" y="264" fill-opacity="0.7">1101 0010 1011</text><text x="90" y="296" fill-opacity="0.28">00 10 11 01 00 11</text></g></svg>"##;
