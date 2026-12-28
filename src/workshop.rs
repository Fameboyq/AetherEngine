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
pub fn build_github_submission_url(name: &str, author: &str, wp_type: &str, tags: &[String], desc: &str) -> String {
    let title = format!("[Workshop] {} by {}", name, author);
    let tags_csv = tags.join(", ");
    let body = format!(
        "### Wallpaper Submission\n\n- **Name:** {name}\n- **Author:** {author}\n- **Type:** {wp_type}\n- **Tags:** {tags_csv}\n- **Description:** {desc}\n\n### Package Attachment\nAttach your exported `.aether` file (or paste a GitHub Release link) below:\n\n<!-- Drag & drop your .aether file here -->\n"
    );
    format!(
        "https://github.com/FameGithub/AetherEngine/issues/new?template=workshop_submission.yml&title={}&body={}",
        urlencoding::encode(&title),
        urlencoding::encode(&body)
    )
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

const PRESET_THUMB_HORIZON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#070B14"/><circle cx="320" cy="145" r="56" fill="#F59E0B" fill-opacity="0.82"/><rect y="185" width="640" height="175" fill="#050810"/><g stroke="#38BDF8" stroke-opacity="0.45" stroke-width="1"><line x1="0" y1="205" x2="640" y2="205"/><line x1="0" y1="235" x2="640" y2="235"/><line x1="0" y1="280" x2="640" y2="280"/><line x1="320" y1="185" x2="80" y2="360"/><line x1="320" y1="185" x2="210" y2="360"/><line x1="320" y1="185" x2="430" y2="360"/><line x1="320" y1="185" x2="560" y2="360"/></g></svg>"##;
const PRESET_THUMB_ARCTIC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#070D16"/><path d="M0 160 Q160 110 320 160 T640 160" fill="none" stroke="#38BDF8" stroke-width="2.5" stroke-opacity="0.75"/><path d="M0 205 Q180 155 360 205 T640 205" fill="none" stroke="#34D399" stroke-width="2.2" stroke-opacity="0.65"/><path d="M0 250 Q160 210 340 250 T640 250" fill="none" stroke="#38BDF8" stroke-width="1.8" stroke-opacity="0.45"/></svg>"##;
const PRESET_THUMB_TOPO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#0A0C10"/><g fill="none" stroke="#475569" stroke-opacity="0.5" stroke-width="1.2"><ellipse cx="260" cy="180" rx="180" ry="95"/><ellipse cx="260" cy="180" rx="135" ry="68" stroke="#38BDF8" stroke-opacity="0.55"/><ellipse cx="260" cy="180" rx="88" ry="42"/><ellipse cx="440" cy="210" rx="120" ry="70"/></g></svg>"##;
const PRESET_THUMB_MATRIX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#05080A"/><g fill="#34D399" font-family="Cascadia Code,monospace" font-size="14" fill-opacity="0.7"><text x="64" y="90">0101 AETHER</text><text x="190" y="150">1100 0xF4</text><text x="340" y="110">&lt;/&gt; RUST</text><text x="450" y="210">0110 60FPS</text><text x="120" y="255">1011 ENGINE</text><text x="310" y="285">0010 LIVE</text></g></svg>"##;
