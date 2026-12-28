use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use wry::http::{header, Request, Response, StatusCode};

use crate::models::{FitMode, WallpaperManifest, WallpaperType};

const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_APP_JS: &str = include_str!("../ui/app.js");

/// Handles all `aether://localhost/...` requests for both the Studio UI and Desktop Wallpaper WebViews.
/// Supports HTTP 206 Partial Content byte-range streaming for smooth, low-RAM 4K video playback.
pub fn handle_protocol_request(
    req: Request<Vec<u8>>,
    wallpapers_root: &Path,
) -> Response<std::borrow::Cow<'static, [u8]>> {
    let uri = req.uri();
    let path = uri.path();
    let query = uri.query().unwrap_or("");

    // 1. Embedded Studio UI files
    match path {
        "/" | "/index.html" => return bytes_response(200, "text/html; charset=utf-8", UI_INDEX_HTML.as_bytes().to_vec()),
        "/styles.css" => return bytes_response(200, "text/css; charset=utf-8", UI_STYLES_CSS.as_bytes().to_vec()),
        "/app.js" => return bytes_response(200, "application/javascript; charset=utf-8", UI_APP_JS.as_bytes().to_vec()),
        _ => {}
    }

    // 1b. Curated Workshop artwork thumbnails
    if let Some(key) = path.strip_prefix("/ws-thumb/") {
        let svg = crate::workshop::preset_thumbnail_svg(key);
        return bytes_response(200, "image/svg+xml; charset=utf-8", svg.as_bytes().to_vec());
    }

    // 2. Wallpaper Player wrapper page: /player?id=...&fit=cover&speed=1&volume=0&muted=true
    if path == "/player" {
        let params = parse_query(query);
        let wp_id = params.get("id").cloned().unwrap_or_default();
        let fit = params.get("fit").cloned().unwrap_or_else(|| "cover".to_string());
        let speed = params.get("speed").cloned().unwrap_or_else(|| "1.0".to_string());
        let volume = params.get("volume").cloned().unwrap_or_else(|| "0.0".to_string());
        let muted = params.get("muted").map(|v| v == "true").unwrap_or(true);

        if let Some(html) = build_player_html(wallpapers_root, &wp_id, &fit, &speed, &volume, muted) {
            return bytes_response(200, "text/html; charset=utf-8", html.into_bytes());
        }
        return bytes_response(404, "text/plain; charset=utf-8", b"Wallpaper not found".to_vec());
    }

    // 3. Wallpaper files: /wp/<id>/<relative_path>
    if let Some(rest) = path.strip_prefix("/wp/") {
        let decoded = urlencoding::decode(rest)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| rest.to_string());
        let mut parts = decoded.splitn(2, '/');
        if let (Some(id), Some(rel)) = (parts.next(), parts.next()) {
            if is_safe_segment(id) {
                if let Some(full_path) = safe_join(&wallpapers_root.join(id), rel) {
                    return serve_file_with_ranges(&req, &full_path);
                }
            }
        }
        return bytes_response(404, "text/plain; charset=utf-8", b"Asset not found".to_vec());
    }

    // 4. Local file preview for Creator Studio (video/image selected via native file picker)
    if path == "/local-file" {
        let params = parse_query(query);
        if let Some(raw_path) = params.get("path") {
            let p = PathBuf::from(raw_path);
            if p.is_file() {
                return serve_file_with_ranges(&req, &p);
            }
        }
        return bytes_response(404, "text/plain; charset=utf-8", b"File not found".to_vec());
    }

    bytes_response(404, "text/plain; charset=utf-8", b"Not Found".to_vec())
}

fn serve_file_with_ranges(
    req: &Request<Vec<u8>>,
    file_path: &Path,
) -> Response<std::borrow::Cow<'static, [u8]>> {
    let Ok(mut file) = File::open(file_path) else {
        return bytes_response(404, "text/plain; charset=utf-8", b"Cannot open file".to_vec());
    };
    let Ok(meta) = file.metadata() else {
        return bytes_response(500, "text/plain; charset=utf-8", b"Metadata error".to_vec());
    };
    let file_size = meta.len();
    let mime = guess_mime(file_path);

    // Handle HTTP Range header for video streaming (essential for <video> looping & seeking in WebView2)
    if let Some(range_val) = req.headers().get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some((start, end)) = parse_range_header(range_val, file_size) {
            let max_chunk: u64 = 2 * 1024 * 1024; // Stream max 2 MB per chunk to keep RAM tiny
            let clamped_end = end.min(start.saturating_add(max_chunk - 1)).min(file_size.saturating_sub(1));
            let chunk_len = (clamped_end - start + 1) as usize;
            let mut buf = vec![0u8; chunk_len];

            if file.seek(SeekFrom::Start(start)).is_ok() && file.read_exact(&mut buf).is_ok() {
                return Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, mime)
                    .header(header::ACCEPT_RANGES, "bytes")
                    .header(
                        header::CONTENT_RANGE,
                        format!("bytes {start}-{clamped_end}/{file_size}"),
                    )
                    .header(header::CONTENT_LENGTH, chunk_len.to_string())
                    .header("Access-Control-Allow-Origin", "*")
                    .body(std::borrow::Cow::Owned(buf))
                    .unwrap();
            }
        }
    }

    // Non-range request: read file (cap direct non-range reads for huge videos via initial 2MB chunk if needed)
    let mut buf = Vec::with_capacity(file_size.min(8 * 1024 * 1024) as usize);
    if file.read_to_end(&mut buf).is_err() {
        return bytes_response(500, "text/plain; charset=utf-8", b"Read error".to_vec());
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, buf.len().to_string())
        .header("Access-Control-Allow-Origin", "*")
        .body(std::borrow::Cow::Owned(buf))
        .unwrap()
}

fn parse_range_header(range: &str, file_size: u64) -> Option<(u64, u64)> {
    if file_size == 0 {
        return None;
    }
    let spec = range.strip_prefix("bytes=")?;
    let first = spec.split(',').next()?.trim();
    let mut parts = first.splitn(2, '-');
    let start_str = parts.next()?.trim();
    let end_str = parts.next()?.trim();

    let start: u64 = if start_str.is_empty() {
        let suffix: u64 = end_str.parse().ok()?;
        file_size.saturating_sub(suffix)
    } else {
        start_str.parse().ok()?
    };

    let end: u64 = if end_str.is_empty() {
        file_size - 1
    } else {
        end_str.parse::<u64>().ok()?.min(file_size - 1)
    };

    if start <= end && start < file_size {
        Some((start, end))
    } else {
        None
    }
}

fn build_player_html(
    wallpapers_root: &Path,
    wp_id: &str,
    fit: &str,
    speed: &str,
    volume: &str,
    muted: bool,
) -> Option<String> {
    if !is_safe_segment(wp_id) {
        return None;
    }
    let wp_dir = wallpapers_root.join(wp_id);
    let manifest_raw = std::fs::read_to_string(wp_dir.join("manifest.json")).ok()?;
    let manifest: WallpaperManifest = serde_json::from_str(&manifest_raw).ok()?;

    let fit_css = match fit {
        "contain" => "contain",
        "stretch" => "fill",
        _ => "cover",
    };

    match manifest.wallpaper_type {
        WallpaperType::Video => {
            let entry_encoded = urlencoding::encode(&manifest.entry);
            let media_url = format!("http://aether.localhost/wp/{wp_id}/{entry_encoded}");
            let is_gif = manifest.entry.to_lowercase().ends_with(".gif");
            let muted_attr = if muted { "muted" } else { "" };

            if is_gif {
                Some(format!(
                    r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;background:#000;}}
img{{width:100%;height:100%;object-fit:{fit_css};display:block;}}
</style></head><body>
<img id="v" src="{media_url}" alt="Live Wallpaper" />
<script>
window.__aetherSetPaused = function(){{}};
window.__aetherSetSpeed = function(){{}};
window.__aetherSetVolume = function(){{}};
window.__aetherSetFit = function(f){{ document.getElementById('v').style.objectFit = f === 'stretch' ? 'fill' : f; }};
window.__aetherSetMouse = function(){{}};
</script></body></html>"#
                ))
            } else {
                Some(format!(
                    r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body{{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;background:#000;}}
video{{width:100%;height:100%;object-fit:{fit_css};display:block;}}
</style></head><body>
<video id="v" src="{media_url}" autoplay loop playsinline {muted_attr}></video>
<script>
const v = document.getElementById('v');
v.playbackRate = parseFloat('{speed}') || 1.0;
v.volume = Math.max(0, Math.min(1, parseFloat('{volume}') || 0));
v.muted = {muted};
v.play().catch(()=>{{ v.muted = true; v.play().catch(()=>{{}}); }});

window.__aetherSetPaused = function(paused) {{
  if (paused) v.pause();
  else v.play().catch(()=>{{}});
}};
window.__aetherSetSpeed = function(s) {{
  v.playbackRate = Math.max(0.25, Math.min(2.5, Number(s) || 1.0));
}};
window.__aetherSetVolume = function(vol, isMuted) {{
  v.volume = Math.max(0, Math.min(1, Number(vol) || 0));
  v.muted = Boolean(isMuted) || v.volume <= 0.001;
}};
window.__aetherSetFit = function(f) {{
  v.style.objectFit = f === 'stretch' ? 'fill' : (f || 'cover');
}};
window.__aetherSetMouse = function(){{}};
</script></body></html>"#
                ))
            }
        }
        WallpaperType::Shader => {
            let shader_path = safe_join(&wp_dir, &manifest.entry)?;
            let frag_src = std::fs::read_to_string(shader_path).ok()?;
            let frag_json = serde_json::to_string(&frag_src).ok()?;

            Some(format!(
                r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;display:block;background:#06080c;}}
</style></head><body>
<canvas id="gl"></canvas>
<script>
const canvas = document.getElementById('gl');
const gl = canvas.getContext('webgl', {{ antialias: false, powerPreference: 'high-performance' }});
const FRAG_BODY = {frag_json};

const vertSrc = `
attribute vec2 a_pos;
void main() {{ gl_Position = vec4(a_pos, 0.0, 1.0); }}
`;

const fragSrc = `
precision highp float;
uniform vec2 iResolution;
uniform float iTime;
uniform vec2 iMouse;
` + FRAG_BODY + `
void main() {{
  vec4 col = vec4(0.0);
  mainImage(col, gl_FragCoord.xy);
  gl_FragColor = vec4(col.rgb, 1.0);
}}
`;

function compile(type, src) {{
  const s = gl.createShader(type);
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {{
    console.error(gl.getShaderInfoLog(s));
  }}
  return s;
}}

const prog = gl.createProgram();
gl.attachShader(prog, compile(gl.VERTEX_SHADER, vertSrc));
gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, fragSrc));
gl.linkProgram(prog);
gl.useProgram(prog);

const buf = gl.createBuffer();
gl.bindBuffer(gl.ARRAY_BUFFER, buf);
gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 1,-1, -1,1, -1,1, 1,-1, 1,1]), gl.STATIC_DRAW);
const loc = gl.getAttribLocation(prog, 'a_pos');
gl.enableVertexAttribArray(loc);
gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

const uRes = gl.getUniformLocation(prog, 'iResolution');
const uTime = gl.getUniformLocation(prog, 'iTime');
const uMouse = gl.getUniformLocation(prog, 'iMouse');

let paused = false;
let speed = parseFloat('{speed}') || 1.0;
let elapsed = 0;
let lastTs = performance.now();
let mx = 0.5, my = 0.5;
let smx = 0.5, smy = 0.5;

function resize() {{
  const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
  canvas.width = Math.floor(window.innerWidth * dpr);
  canvas.height = Math.floor(window.innerHeight * dpr);
  gl.viewport(0, 0, canvas.width, canvas.height);
}}
window.addEventListener('resize', resize);
resize();

window.__aetherSetPaused = function(p) {{ paused = Boolean(p); lastTs = performance.now(); }};
window.__aetherSetSpeed = function(s) {{ speed = Math.max(0.1, Math.min(3.0, Number(s) || 1.0)); }};
window.__aetherSetVolume = function(){{}};
window.__aetherSetFit = function(){{}};
window.__aetherSetMouse = function(nx, ny) {{ mx = nx; my = 1.0 - ny; }};

function frame(now) {{
  requestAnimationFrame(frame);
  if (paused) return;
  const dt = Math.min((now - lastTs) / 1000, 0.1);
  lastTs = now;
  elapsed += dt * speed;
  smx += (mx - smx) * 0.08;
  smy += (my - smy) * 0.08;
  gl.uniform2f(uRes, canvas.width, canvas.height);
  gl.uniform1f(uTime, elapsed);
  gl.uniform2f(uMouse, smx * canvas.width, smy * canvas.height);
  gl.drawArrays(gl.TRIANGLES, 0, 6);
}}
requestAnimationFrame(frame);
</script></body></html>"#
            ))
        }
        WallpaperType::Html => {
            let entry_path = safe_join(&wp_dir, &manifest.entry)?;
            let mut html = std::fs::read_to_string(entry_path).ok()?;
            // Inject standard AetherEngine control hooks if the HTML wallpaper doesn't define them
            let bridge = format!(
                r#"<script>
window.__aetherSpeed = parseFloat('{speed}') || 1.0;
window.__aetherPaused = false;
window.__aetherMouse = {{ x: 0.5, y: 0.5 }};
if (!window.__aetherSetPaused) window.__aetherSetPaused = function(p){{ window.__aetherPaused = Boolean(p); window.dispatchEvent(new CustomEvent('aether:pause', {{ detail: window.__aetherPaused }})); }};
if (!window.__aetherSetSpeed) window.__aetherSetSpeed = function(s){{ window.__aetherSpeed = Number(s) || 1.0; window.dispatchEvent(new CustomEvent('aether:speed', {{ detail: window.__aetherSpeed }})); }};
if (!window.__aetherSetVolume) window.__aetherSetVolume = function(v,m){{ window.dispatchEvent(new CustomEvent('aether:volume', {{ detail: {{ volume: v, muted: m }} }})); }};
if (!window.__aetherSetFit) window.__aetherSetFit = function(){{}};
if (!window.__aetherSetMouse) window.__aetherSetMouse = function(x,y){{ window.__aetherMouse = {{ x, y }}; window.dispatchEvent(new CustomEvent('aether:mouse', {{ detail: {{ x, y }} }})); }};
</script>"#
            );
            if let Some(pos) = html.find("</head>") {
                html.insert_str(pos, &bridge);
            } else {
                html.push_str(&bridge);
            }
            Some(html)
        }
    }
}

pub fn fit_mode_str(fit: &FitMode) -> &'static str {
    match fit {
        FitMode::Cover => "cover",
        FitMode::Contain => "contain",
        FitMode::Stretch => "stretch",
    }
}

fn bytes_response(
    status: u16,
    content_type: &str,
    body: Vec<u8>,
) -> Response<std::borrow::Cow<'static, [u8]>> {
    Response::builder()
        .status(StatusCode::from_u16(status).unwrap_or(StatusCode::OK))
        .header(header::CONTENT_TYPE, content_type)
        .header("Access-Control-Allow-Origin", "*")
        .body(std::borrow::Cow::Owned(body))
        .unwrap()
}

fn is_safe_segment(s: &str) -> bool {
    !s.is_empty() && !s.contains('/') && !s.contains('\\') && !s.contains("..")
}

fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut out = base.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(c) => out.push(c),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

fn parse_query(query: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let dk = urlencoding::decode(k).map(|c| c.into_owned()).unwrap_or_else(|_| k.to_string());
            let dv = urlencoding::decode(v).map(|c| c.into_owned()).unwrap_or_else(|_| v.to_string());
            map.insert(dk, dv);
        }
    }
    map
}

fn guess_mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("mp4") | Some("m4v") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mkv") => "video/x-matroska",
        Some("mov") => "video/quicktime",
        Some("gif") => "image/gif",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("glsl") | Some("frag") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
