use std::fs;
use std::path::Path;

use crate::models::{WallpaperManifest, WallpaperType};

struct BuiltinSpec {
    id: &'static str,
    name: &'static str,
    author: &'static str,
    description: &'static str,
    wallpaper_type: WallpaperType,
    entry: &'static str,
    tags: &'static [&'static str],
    resolution: &'static str,
    fps: u32,
    accent: &'static str,
    content: &'static str,
    thumbnail_svg: &'static str,
}

/// Seeds 6 handcrafted, zero-dependency, 60 FPS built-in live wallpapers on first launch.
pub fn ensure_builtins(wallpapers_root: &Path) {
    let _ = fs::create_dir_all(wallpapers_root);

    for spec in builtin_specs() {
        let dir = wallpapers_root.join(spec.id);
        let manifest_path = dir.join("manifest.json");
        if manifest_path.exists() {
            continue;
        }
        if fs::create_dir_all(&dir).is_err() {
            continue;
        }

        let _ = fs::write(dir.join(spec.entry), spec.content);
        let _ = fs::write(dir.join("thumb.svg"), spec.thumbnail_svg);

        let manifest = WallpaperManifest {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            author: spec.author.to_string(),
            version: "1.0.0".to_string(),
            wallpaper_type: spec.wallpaper_type,
            entry: spec.entry.to_string(),
            thumbnail: "thumb.svg".to_string(),
            description: spec.description.to_string(),
            tags: spec.tags.iter().map(|t| t.to_string()).collect(),
            resolution: spec.resolution.to_string(),
            fps: spec.fps,
            builtin: true,
            created_at: "2026-12-28".to_string(),
            source_url: Some("https://github.com/FameGithub/AetherEngine".to_string()),
            file_size_bytes: spec.content.len() as u64,
            preview_accent: Some(spec.accent.to_string()),
        };

        if let Ok(json) = serde_json::to_string_pretty(&manifest) {
            let _ = fs::write(manifest_path, json);
        }
    }
}

fn builtin_specs() -> Vec<BuiltinSpec> {
    vec![
        BuiltinSpec {
            id: "builtin-aether-flow",
            name: "Aether Flow",
            author: "Fame Github",
            description: "Signature deep-space fluid aurora GLSL shader with smooth cursor magnetism and obsidian lighting.",
            wallpaper_type: WallpaperType::Shader,
            entry: "shader.glsl",
            tags: &["Shader", "Abstract", "Interactive", "4K"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#38BDF8",
            content: SHADER_AETHER_FLOW,
            thumbnail_svg: THUMB_AETHER_FLOW,
        },
        BuiltinSpec {
            id: "builtin-solar-telemetry",
            name: "Solar Telemetry HUD",
            author: "Fame Github",
            description: "Swiss-minimalist live desktop clock, orbital geometry and ambient audio-style waveform for clean developer setups.",
            wallpaper_type: WallpaperType::Html,
            entry: "index.html",
            tags: &["Interactive", "Minimal", "Clock", "Developer"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#34D399",
            content: HTML_SOLAR_TELEMETRY,
            thumbnail_svg: THUMB_SOLAR_TELEMETRY,
        },
        BuiltinSpec {
            id: "builtin-obsidian-grid",
            name: "Obsidian Kinetic Grid",
            author: "Fame Github",
            description: "Tactile isometric wave grid that bends and illuminates smoothly around your mouse cursor at 60 FPS.",
            wallpaper_type: WallpaperType::Html,
            entry: "index.html",
            tags: &["Interactive", "Minimal", "Gaming", "3D"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#38BDF8",
            content: HTML_OBSIDIAN_GRID,
            thumbnail_svg: THUMB_OBSIDIAN_GRID,
        },
        BuiltinSpec {
            id: "builtin-ember-drift",
            name: "Ember Drift",
            author: "Fame Github",
            description: "Volumetric drifting warm amber embers and soft atmospheric heat shimmer rendered natively on GPU.",
            wallpaper_type: WallpaperType::Shader,
            entry: "shader.glsl",
            tags: &["Shader", "Gaming", "Dark", "4K"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#F59E0B",
            content: SHADER_EMBER_DRIFT,
            thumbnail_svg: THUMB_EMBER_DRIFT,
        },
        BuiltinSpec {
            id: "builtin-cyber-rain",
            name: "Midnight Rain Glass",
            author: "Fame Github",
            description: "Atmospheric rain-streaked glass with distant blurred cyan and amber city bokeh lights.",
            wallpaper_type: WallpaperType::Shader,
            entry: "shader.glsl",
            tags: &["Shader", "Cyberpunk", "Chill", "4K"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#22D3EE",
            content: SHADER_CYBER_RAIN,
            thumbnail_svg: THUMB_CYBER_RAIN,
        },
        BuiltinSpec {
            id: "builtin-starfield-warp",
            name: "Deep Starfield Parallax",
            author: "Fame Github",
            description: "Ultra-low-CPU layered monochrome starfield with smooth mouse parallax depth and subtle nebula dust.",
            wallpaper_type: WallpaperType::Html,
            entry: "index.html",
            tags: &["Interactive", "Space", "Minimal", "Low CPU"],
            resolution: "Dynamic 4K",
            fps: 60,
            accent: "#94A3B8",
            content: HTML_STARFIELD_WARP,
            thumbnail_svg: THUMB_STARFIELD_WARP,
        },
    ]
}

const SHADER_AETHER_FLOW: &str = r#"
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = hash(i);
    float b = hash(i + vec2(1.0, 0.0));
    float c = hash(i + vec2(0.0, 1.0));
    float d = hash(i + vec2(1.0, 1.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.8, 0.6, -0.6, 0.8);
    for (int i = 0; i < 5; i++) {
        v += a * noise(p);
        p = rot * p * 2.02;
        a *= 0.5;
    }
    return v;
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec2 p = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    vec2 m = (iMouse.xy - 0.5 * iResolution.xy) / iResolution.y;

    float t = iTime * 0.22;
    vec2 q = vec2(fbm(p * 1.6 + vec2(0.0, t)), fbm(p * 1.6 + vec2(5.2, -t * 0.8)));
    vec2 r = vec2(fbm(p * 1.9 + 2.4 * q + vec2(1.7, 9.2) + 0.18 * t), fbm(p * 1.9 + 2.4 * q + vec2(8.3, 2.8) - 0.14 * t));
    float f = fbm(p * 1.5 + 2.2 * r);

    float mouseGlow = exp(-length(p - m) * 2.6) * 0.35;

    vec3 obsidian = vec3(0.035, 0.043, 0.062);
    vec3 deepSlate = vec3(0.055, 0.125, 0.195);
    vec3 skyCyan = vec3(0.18, 0.68, 0.92);
    vec3 emerald = vec3(0.14, 0.72, 0.56);
    vec3 warmGold = vec3(0.88, 0.62, 0.28);

    vec3 col = mix(obsidian, deepSlate, smoothstep(0.18, 0.72, f));
    col = mix(col, skyCyan * 0.85, smoothstep(0.45, 0.92, length(q)) * 0.65);
    col += emerald * smoothstep(0.62, 0.98, f * r.x) * 0.42;
    col += warmGold * smoothstep(0.75, 1.0, r.y * f) * 0.22;
    col += skyCyan * mouseGlow;

    // Subtle vignette
    float vig = 1.0 - dot(uv - 0.5, uv - 0.5) * 0.85;
    col *= clamp(vig, 0.35, 1.0);
    fragColor = vec4(col, 1.0);
}
"#;

const SHADER_EMBER_DRIFT: &str = r#"
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.1, 289.7))) * 43758.5453); }
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f*f*(3.0-2.0*f);
    return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y);
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec2 p = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime * 0.35;

    // Warm volcanic backdrop
    vec3 col = mix(vec3(0.03, 0.028, 0.035), vec3(0.14, 0.055, 0.025), pow(1.0 - uv.y, 1.9));
    float mist = noise(p * 2.5 - vec2(0.0, t * 0.6)) * noise(p * 5.0 + vec2(t * 0.3, -t));
    col += vec3(0.65, 0.22, 0.05) * mist * (1.0 - uv.y * 0.7) * 0.45;

    // Layered glowing embers
    for (float layer = 1.0; layer <= 3.0; layer += 1.0) {
        vec2 g = p * (6.0 * layer);
        g.y -= t * (1.2 + layer * 0.55);
        g.x += sin(g.y * 0.6 + t + layer * 2.0) * 0.45;
        vec2 id = floor(g);
        vec2 f = fract(g) - 0.5;
        float h = hash(id + layer * 19.3);
        if (h > 0.74) {
            vec2 offset = vec2(hash(id + 3.1) - 0.5, hash(id + 7.7) - 0.5) * 0.6;
            float d = length(f - offset);
            float flicker = 0.65 + 0.35 * sin(iTime * 5.0 + h * 40.0);
            float spark = smoothstep(0.14 / layer + 0.04, 0.0, d) * flicker;
            vec3 emberCol = mix(vec3(1.0, 0.42, 0.08), vec3(1.0, 0.85, 0.45), fract(h * 13.0));
            col += emberCol * spark * (1.3 / layer);
        }
    }
    col *= 1.0 - dot(uv - 0.5, uv - 0.5) * 0.7;
    fragColor = vec4(col, 1.0);
}
"#;

const SHADER_CYBER_RAIN: &str = r#"
float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
vec3 cityBokeh(vec2 uv) {
    vec3 col = mix(vec3(0.025, 0.035, 0.06), vec3(0.05, 0.08, 0.13), uv.y);
    for (float i = 0.0; i < 14.0; i += 1.0) {
        vec2 pos = vec2(fract(sin(i * 12.7) * 437.5), 0.15 + 0.65 * fract(sin(i * 78.2) * 234.1));
        float r = 0.05 + 0.09 * fract(sin(i * 33.9) * 191.7);
        float d = length((uv - pos) * vec2(1.77, 1.0));
        vec3 c = mod(i, 3.0) < 1.0 ? vec3(0.15, 0.72, 0.92) : (mod(i, 3.0) < 2.0 ? vec3(0.95, 0.58, 0.18) : vec3(0.18, 0.82, 0.62));
        col += c * smoothstep(r, r * 0.1, d) * 0.16;
    }
    return col;
}
vec2 rainLayer(vec2 uv, float t, float scale) {
    vec2 aspect = vec2(2.0, 1.0);
    vec2 st = uv * scale * aspect;
    st.y += t * 0.25;
    vec2 id = floor(st);
    vec2 gv = fract(st) - 0.5;
    float n = hash21(id);
    t += n * 6.2831;
    float w = uv.y * 10.0;
    float x = (n - 0.5) * 0.8;
    x += (0.4 - abs(x)) * sin(3.0 * w) * pow(sin(w), 6.0) * 0.45;
    float y = -sin(t + sin(t + sin(t) * 0.5)) * 0.45;
    y -= (gv.x - x) * (gv.x - x);
    vec2 dropPos = (gv - vec2(x, y)) / aspect;
    float drop = smoothstep(0.05, 0.025, length(dropPos));
    vec2 trailPos = (gv - vec2(x, t * 0.25)) / aspect;
    trailPos.y = (fract(trailPos.y * 8.0) - 0.5) / 8.0;
    float trail = smoothstep(0.03, 0.01, length(trailPos));
    float fogTrail = smoothstep(-0.05, 0.05, dropPos.y);
    fogTrail *= smoothstep(0.5, y, gv.y);
    trail *= fogTrail;
    return (dropPos * drop + trailPos * trail * 0.5);
}
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    float t = iTime * 0.85;
    vec2 offs = rainLayer(uv, t, 8.0) * 1.4 + rainLayer(uv * 1.35 + 0.17, t * 1.15, 13.0) * 0.9;
    vec3 col = cityBokeh(uv + offs * 1.8);
    col += vec3(0.45, 0.78, 0.95) * length(offs) * 2.2;
    col *= 1.0 - dot(uv - 0.5, uv - 0.5) * 0.65;
    fragColor = vec4(col, 1.0);
}
"#;

const HTML_SOLAR_TELEMETRY: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
*{box-sizing:border-box;margin:0;padding:0}
html,body{width:100vw;height:100vh;overflow:hidden;background:#080A0E;color:#F3F5F8;font-family:'Segoe UI Variable Display','Segoe UI',system-ui,sans-serif;user-select:none}
canvas{position:fixed;inset:0;width:100%;height:100%}
.hud{position:fixed;inset:0;display:flex;flex-direction:column;justify-content:center;align-items:center;pointer-events:none;z-index:2}
.time{font-size:clamp(4rem,10vw,8.5rem);font-weight:200;letter-spacing:-0.04em;font-variant-numeric:tabular-nums;line-height:1;color:rgba(243,245,248,0.94)}
.date{margin-top:16px;font-size:clamp(0.9rem,1.4vw,1.15rem);letter-spacing:0.24em;text-transform:uppercase;color:rgba(155,163,180,0.75);font-weight:500}
.tag{position:fixed;bottom:34px;font-family:'Cascadia Code',monospace;font-size:12px;letter-spacing:0.18em;color:rgba(56,189,248,0.65);text-transform:uppercase}
</style></head><body>
<canvas id="c"></canvas>
<div class="hud">
  <div class="time" id="time">00:00</div>
  <div class="date" id="date">AETHERENGINE</div>
</div>
<div class="tag">AETHER TELEMETRY · LIVE SURFACE</div>
<script>
const c = document.getElementById('c');
const ctx = c.getContext('2d');
const timeEl = document.getElementById('time');
const dateEl = document.getElementById('date');
let w, h, dpr;
let t = 0, last = performance.now(), mx = 0.5, my = 0.5;

function resize(){
  dpr = Math.min(window.devicePixelRatio || 1, 2);
  w = window.innerWidth; h = window.innerHeight;
  c.width = w * dpr; c.height = h * dpr;
  ctx.setTransform(dpr,0,0,dpr,0,0);
}
window.addEventListener('resize', resize);
resize();

function updateClock(){
  const now = new Date();
  const hh = String(now.getHours()).padStart(2,'0');
  const mm = String(now.getMinutes()).padStart(2,'0');
  const ss = String(now.getSeconds()).padStart(2,'0');
  timeEl.textContent = `${hh}:${mm}:${ss}`;
  dateEl.textContent = now.toLocaleDateString(undefined, { weekday:'long', day:'numeric', month:'long', year:'numeric' });
}
updateClock();
setInterval(updateClock, 1000);

function draw(now){
  requestAnimationFrame(draw);
  if (window.__aetherPaused) { last = now; return; }
  const dt = Math.min((now - last)/1000, 0.1) * (window.__aetherSpeed || 1);
  last = now; t += dt;
  const m = window.__aetherMouse || { x:0.5, y:0.5 };
  mx += (m.x - mx) * 0.06; my += (m.y - my) * 0.06;

  ctx.fillStyle = '#080A0E';
  ctx.fillRect(0,0,w,h);

  const cx = w * 0.5 + (mx - 0.5) * 32;
  const cy = h * 0.5 + (my - 0.5) * 24;

  // Soft atmospheric halo
  const grad = ctx.createRadialGradient(cx, cy, 40, cx, cy, Math.max(w,h)*0.55);
  grad.addColorStop(0, 'rgba(56,189,248,0.11)');
  grad.addColorStop(0.45, 'rgba(52,211,153,0.04)');
  grad.addColorStop(1, 'rgba(8,10,14,0)');
  ctx.fillStyle = grad;
  ctx.fillRect(0,0,w,h);

  // Subtle architectural orbital rings
  const baseR = Math.min(w,h) * 0.30;
  for (let i = 0; i < 3; i++){
    const r = baseR + i * 58;
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.strokeStyle = `rgba(255,255,255,${0.055 - i*0.013})`;
    ctx.lineWidth = 1;
    ctx.stroke();

    const angle = t * (0.22 - i*0.05) + i * 2.1;
    const px = cx + Math.cos(angle) * r;
    const py = cy + Math.sin(angle) * r;
    ctx.beginPath();
    ctx.arc(px, py, 3.2 - i*0.5, 0, Math.PI*2);
    ctx.fillStyle = i === 0 ? '#38BDF8' : (i === 1 ? '#34D399' : '#94A3B8');
    ctx.fill();
  }

  // Subtle horizon telemetry waveform
  ctx.beginPath();
  for (let x = 0; x <= w; x += 6){
    const nx = x / w;
    const env = Math.sin(nx * Math.PI);
    const y = h * 0.78 + (Math.sin(nx * 14 + t * 1.4) * 12 + Math.cos(nx * 29 - t * 2.1) * 5) * env;
    if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  }
  ctx.strokeStyle = 'rgba(56,189,248,0.22)';
  ctx.lineWidth = 1.25;
  ctx.stroke();
}
requestAnimationFrame(draw);
</script></body></html>"#;

const HTML_OBSIDIAN_GRID: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;display:block;background:#07090D}
</style></head><body>
<canvas id="c"></canvas>
<script>
const c = document.getElementById('c');
const ctx = c.getContext('2d');
let w, h, dpr, t = 0, last = performance.now(), mx = 0.5, my = 0.5;
function resize(){
  dpr = Math.min(window.devicePixelRatio || 1, 1.5);
  w = window.innerWidth; h = window.innerHeight;
  c.width = w*dpr; c.height = h*dpr;
  ctx.setTransform(dpr,0,0,dpr,0,0);
}
window.addEventListener('resize', resize);
resize();

function draw(now){
  requestAnimationFrame(draw);
  if (window.__aetherPaused) { last = now; return; }
  const dt = Math.min((now - last)/1000, 0.1) * (window.__aetherSpeed || 1);
  last = now; t += dt;
  const m = window.__aetherMouse || { x:0.5, y:0.5 };
  mx += (m.x - mx) * 0.1; my += (m.y - my) * 0.1;

  ctx.fillStyle = '#07090D';
  ctx.fillRect(0,0,w,h);

  const spacing = 42;
  const cols = Math.ceil(w / spacing) + 2;
  const rows = Math.ceil(h / spacing) + 2;
  const mpx = mx * w, mpy = my * h;

  for (let r = 0; r < rows; r++){
    for (let col = 0; col < cols; col++){
      const bx = col * spacing;
      const by = r * spacing;
      const wave = Math.sin(col * 0.28 + t * 1.4) * Math.cos(r * 0.28 - t * 1.1);
      const dx = bx - mpx, dy = by - mpy;
      const dist = Math.sqrt(dx*dx + dy*dy);
      const influence = Math.max(0, 1 - dist / 260);
      const x = bx + (dx / (dist + 1)) * influence * 18 + wave * 4;
      const y = by + (dy / (dist + 1)) * influence * 18 + wave * 4;
      const radius = 1.4 + influence * 2.8 + (wave + 1) * 0.45;
      const alpha = 0.16 + influence * 0.72 + (wave + 1) * 0.08;

      ctx.beginPath();
      ctx.arc(x, y, radius, 0, Math.PI*2);
      ctx.fillStyle = influence > 0.2
        ? `rgba(56,189,248,${alpha.toFixed(3)})`
        : `rgba(148,163,184,${(alpha * 0.65).toFixed(3)})`;
      ctx.fill();
    }
  }
}
requestAnimationFrame(draw);
</script></body></html>"#;

const HTML_STARFIELD_WARP: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;display:block;background:#05070B}
</style></head><body>
<canvas id="c"></canvas>
<script>
const c = document.getElementById('c');
const ctx = c.getContext('2d');
let w, h, dpr, last = performance.now(), mx = 0.5, my = 0.5;
const stars = Array.from({length: 260}, () => ({
  x: (Math.random() - 0.5) * 2,
  y: (Math.random() - 0.5) * 2,
  z: Math.random(),
  s: 0.6 + Math.random() * 1.6,
  tint: Math.random() > 0.82 ? '#38BDF8' : '#E2E8F0'
}));

function resize(){
  dpr = Math.min(window.devicePixelRatio || 1, 1.5);
  w = window.innerWidth; h = window.innerHeight;
  c.width = w*dpr; c.height = h*dpr;
  ctx.setTransform(dpr,0,0,dpr,0,0);
}
window.addEventListener('resize', resize);
resize();

function draw(now){
  requestAnimationFrame(draw);
  if (window.__aetherPaused) { last = now; return; }
  const dt = Math.min((now - last)/1000, 0.1) * (window.__aetherSpeed || 1);
  last = now;
  const m = window.__aetherMouse || { x:0.5, y:0.5 };
  mx += (m.x - mx) * 0.06; my += (m.y - my) * 0.06;

  ctx.fillStyle = 'rgba(5,7,11,0.35)';
  ctx.fillRect(0,0,w,h);

  const cx = w * 0.5 + (mx - 0.5) * 110;
  const cy = h * 0.5 + (my - 0.5) * 70;

  for (const st of stars){
    st.z -= dt * 0.085;
    if (st.z <= 0.02){
      st.z = 1.0;
      st.x = (Math.random() - 0.5) * 2;
      st.y = (Math.random() - 0.5) * 2;
    }
    const sx = cx + (st.x / st.z) * (w * 0.45);
    const sy = cy + (st.y / st.z) * (h * 0.45);
    const r = (1.0 - st.z) * st.s * 1.8;
    const alpha = Math.min(1, (1.0 - st.z) * 1.3);
    if (sx < -10 || sx > w + 10 || sy < -10 || sy > h + 10) continue;
    ctx.globalAlpha = alpha;
    ctx.fillStyle = st.tint;
    ctx.beginPath();
    ctx.arc(sx, sy, Math.max(0.5, r), 0, Math.PI*2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}
requestAnimationFrame(draw);
</script></body></html>"#;

const THUMB_AETHER_FLOW: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><radialGradient id="g1" cx="35%" cy="40%" r="70%"><stop offset="0%" stop-color="#38BDF8" stop-opacity="0.65"/><stop offset="48%" stop-color="#0E3654" stop-opacity="0.55"/><stop offset="100%" stop-color="#080B10"/></radialGradient><radialGradient id="g2" cx="72%" cy="62%" r="50%"><stop offset="0%" stop-color="#34D399" stop-opacity="0.42"/><stop offset="100%" stop-color="#080B10" stop-opacity="0"/></radialGradient></defs><rect width="640" height="360" fill="#080B10"/><rect width="640" height="360" fill="url(#g1)"/><rect width="640" height="360" fill="url(#g2)"/><path d="M-20 250 C140 160, 260 310, 420 190 C520 115, 590 155, 660 110" fill="none" stroke="#38BDF8" stroke-opacity="0.45" stroke-width="2"/><path d="M-20 280 C160 200, 290 330, 450 220 C545 155, 600 185, 660 150" fill="none" stroke="#34D399" stroke-opacity="0.3" stroke-width="1.5"/></svg>"##;

const THUMB_SOLAR_TELEMETRY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#080A0E"/><circle cx="320" cy="180" r="105" fill="none" stroke="#FFFFFF" stroke-opacity="0.09"/><circle cx="320" cy="180" r="142" fill="none" stroke="#FFFFFF" stroke-opacity="0.05"/><circle cx="425" cy="180" r="4" fill="#38BDF8"/><circle cx="220" cy="78" r="3" fill="#34D399"/><text x="320" y="192" text-anchor="middle" fill="#F3F5F8" font-family="Segoe UI,sans-serif" font-size="52" font-weight="200" letter-spacing="-2">23:45</text><path d="M40 286 Q180 260 320 286 T600 286" fill="none" stroke="#38BDF8" stroke-opacity="0.4" stroke-width="1.5"/></svg>"##;

const THUMB_OBSIDIAN_GRID: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><radialGradient id="og" cx="58%" cy="48%" r="48%"><stop offset="0%" stop-color="#38BDF8" stop-opacity="0.35"/><stop offset="100%" stop-color="#07090D" stop-opacity="0"/></radialGradient></defs><rect width="640" height="360" fill="#07090D"/><rect width="640" height="360" fill="url(#og)"/><g fill="#94A3B8" fill-opacity="0.38"><circle cx="96" cy="90" r="2"/><circle cx="160" cy="90" r="2"/><circle cx="224" cy="90" r="2.2"/><circle cx="288" cy="90" r="2.5"/><circle cx="352" cy="90" r="3" fill="#38BDF8"/><circle cx="416" cy="90" r="2.5" fill="#38BDF8"/><circle cx="480" cy="90" r="2"/><circle cx="544" cy="90" r="2"/><circle cx="96" cy="150" r="2"/><circle cx="160" cy="150" r="2.2"/><circle cx="224" cy="150" r="2.5"/><circle cx="288" cy="150" r="3.2" fill="#38BDF8"/><circle cx="352" cy="150" r="4" fill="#38BDF8"/><circle cx="416" cy="150" r="3.4" fill="#38BDF8"/><circle cx="480" cy="150" r="2.2"/><circle cx="544" cy="150" r="2"/><circle cx="96" cy="210" r="2"/><circle cx="160" cy="210" r="2"/><circle cx="224" cy="210" r="2.4"/><circle cx="288" cy="210" r="3" fill="#38BDF8"/><circle cx="352" cy="210" r="3.6" fill="#38BDF8"/><circle cx="416" cy="210" r="2.8" fill="#38BDF8"/><circle cx="480" cy="210" r="2"/><circle cx="544" cy="210" r="2"/><circle cx="96" cy="270" r="2"/><circle cx="160" cy="270" r="2"/><circle cx="224" cy="270" r="2"/><circle cx="288" cy="270" r="2.2"/><circle cx="352" cy="270" r="2.4"/><circle cx="416" cy="270" r="2.2"/><circle cx="480" cy="270" r="2"/><circle cx="544" cy="270" r="2"/></g></svg>"##;

const THUMB_EMBER_DRIFT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><defs><linearGradient id="eb" x1="0" y1="1" x2="0" y2="0"><stop offset="0%" stop-color="#3A1508"/><stop offset="55%" stop-color="#130B0D"/><stop offset="100%" stop-color="#09090D"/></linearGradient></defs><rect width="640" height="360" fill="url(#eb)"/><g fill="#F59E0B"><circle cx="140" cy="240" r="3.5" fill-opacity="0.9"/><circle cx="220" cy="180" r="2.5" fill-opacity="0.75"/><circle cx="310" cy="260" r="4" fill-opacity="0.95"/><circle cx="390" cy="150" r="3" fill-opacity="0.8"/><circle cx="470" cy="220" r="3.5" fill-opacity="0.85"/><circle cx="515" cy="120" r="2" fill-opacity="0.65"/><circle cx="265" cy="110" r="2.2" fill-opacity="0.6"/><circle cx="420" cy="285" r="4.2" fill="#FDE68A" fill-opacity="0.9"/></g></svg>"##;

const THUMB_CYBER_RAIN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#080D16"/><circle cx="190" cy="150" r="56" fill="#22D3EE" fill-opacity="0.18"/><circle cx="445" cy="200" r="68" fill="#F59E0B" fill-opacity="0.16"/><circle cx="330" cy="120" r="42" fill="#34D399" fill-opacity="0.14"/><g stroke="#BAE6FD" stroke-opacity="0.35" stroke-width="1.5" stroke-linecap="round"><line x1="120" y1="60" x2="120" y2="118"/><line x1="245" y1="140" x2="245" y2="220"/><line x1="360" y1="80" x2="360" y2="152"/><line x1="490" y1="115" x2="490" y2="195"/><line x1="560" y1="185" x2="560" y2="255"/></g></svg>"##;

const THUMB_STARFIELD_WARP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360"><rect width="640" height="360" fill="#05070B"/><g fill="#E2E8F0"><circle cx="110" cy="80" r="1.4" fill-opacity="0.6"/><circle cx="190" cy="210" r="2" fill-opacity="0.85"/><circle cx="280" cy="120" r="1.2" fill-opacity="0.5"/><circle cx="360" cy="260" r="2.2" fill="#38BDF8"/><circle cx="470" cy="95" r="1.8" fill-opacity="0.8"/><circle cx="540" cy="190" r="2.4" fill-opacity="0.9"/><circle cx="410" cy="165" r="1.3" fill-opacity="0.55"/><circle cx="150" cy="295" r="1.8" fill="#38BDF8" fill-opacity="0.85"/><circle cx="505" cy="290" r="1.4" fill-opacity="0.6"/></g></svg>"##;
