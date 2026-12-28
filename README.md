<div align="center">

<img src="assets/icon.png" alt="AetherEngine Icon" width="88" />

# AetherEngine

**Ultra-lightweight, open-source live wallpaper engine & community workshop for Windows — written in Rust.**

[![Rust](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%2024H2-0078D4?style=flat-square&logo=windows&logoColor=white)](#)
[![Download .exe](https://img.shields.io/badge/Download-AetherEngine.exe%20(2.5%20MB)-FAFAFA?style=flat-square&logoColor=black)](https://github.com/Fameboyq/AetherEngine/releases/latest/download/AetherEngine.exe)
[![License: MIT](https://img.shields.io/badge/License-MIT-38BDF8?style=flat-square)](LICENSE)

*Single standalone `.exe` (~2.5 MB) · No installer or folders · 0% GPU/CPU in games · Native Win32 `WorkerW` · Built-in Community Workshop*

### [Download `AetherEngine.exe` (Latest Release)](https://github.com/Fameboyq/AetherEngine/releases/latest/download/AetherEngine.exe)

*Just download the single `.exe` file and double-click — everything (UI, 6 live wallpapers, 12 themes, Workshop) is embedded inside.*

</div>

---

## Why AetherEngine?

Most live wallpaper apps either sit behind paywalls, bundle a heavy Chromium runtime, or break after Windows 11 24H2 updates. **AetherEngine** combines a tiny native **Rust + Win32** core with Windows' built-in hardware-accelerated **WebView2** surface and an **open GitHub-powered Community Workshop**.

| Feature | AetherEngine | Traditional Paid Apps |
|---|---|---|
| **Price & License** | 100% Free & Open Source (MIT) | Paid / Closed Source |
| **Core Engine** | Native Rust + Win32 API | Heavy C++ / Electron bundles |
| **Windows 11 24H2 Ready** | Native dual-path `Progman`/`WorkerW` | Often breaks on updates |
| **Game Auto-Pause** | Instant `0%` render pause on fullscreen games & battery | Manual / high overhead |
| **4K Video Streaming** | Custom `HTTP 206` chunked byte-range protocol | High RAM buffering |
| **Community Workshop** | Open `.aether` packages + 1-click GitHub catalog | Platform-locked |
| **Built-in Creator Studio** | Video frame capture, live GLSL editor & `.aether` packer | External editor required |

---

## Key Features

- **Native Windows Desktop Attachment** — Cleanly embeds behind desktop icons on **Windows 10** and **Windows 11 (including 24H2)** with full multi-monitor support (individual displays or span across all screens).
- **4K Video, GLSL Shaders & Interactive HTML** — Play `.mp4`, `.webm`, `.mkv`, `.gif`, GPU-accelerated Shadertoy-style GLSL fragment shaders, and interactive HTML5/Canvas scenes with smooth desktop cursor tracking.
- **Smart Auto-Pause & Battery Saver** — Automatically detects DirectX/Vulkan exclusive fullscreen AND borderless fullscreen games (`SHQueryUserNotificationState` + foreground monitor bounds) to pause playback instantly.
- **Built-in Community Workshop** — Browse, search, filter, and install community wallpapers in 1 click, or install directly from any `.aether` / `.mp4` URL.
- **Creator Studio & `.aether` Packaging** — Drop in a video or write a live GLSL shader with real-time preview, snap a cover frame, build a portable `.aether` bundle to share with friends, and submit directly to the GitHub Workshop.
- **Obsidian Precision UI + System Tray** — Clean, distraction-free studio interface with instant **English / Русский** switching, native Windows 11 dark titlebar, tray controls, and optional Start with Windows.

---

## Built-in Live Wallpapers (60 FPS Out of the Box)

1. **Aether Flow** — Deep-space fluid aurora GLSL shader with cursor magnetism
2. **Solar Telemetry HUD** — Minimalist live clock, orbital geometry & horizon waveform
3. **Obsidian Kinetic Grid** — Cursor-reactive tactile dot matrix
4. **Ember Drift** — Volumetric glowing embers GLSL shader
5. **Midnight Rain Glass** — Refracted rain-streaked glass with city bokeh
6. **Deep Starfield Parallax** — Ultra-low-CPU interactive 3D starfield

---

## Build From Source

### Prerequisites
- Windows 10 or Windows 11 (WebView2 Runtime is pre-installed on Windows 11)
- [Rust (stable MSVC)](https://rustup.rs/) + Visual Studio C++ Build Tools

### Compile & Run
```powershell
git clone https://github.com/Fameboyq/AetherEngine.git
cd AetherEngine
cargo run --release
```

The standalone release binary will be created at:
```text
target/release/AetherEngine.exe
```

---

## Community Workshop & Sharing

Want to share your own live wallpapers with the world?
Read the [Workshop Submission Guide](workshop/SUBMISSION_GUIDE.md) or use the **Create & Share** tab right inside AetherEngine to export a `.aether` package and submit it via GitHub Issues / Pull Requests.

---

## Architecture

```text
AetherEngine
├── src/main.rs         # Event loop (tao), dual WebView2 orchestration & IPC router
├── src/desktop.rs      # Win32 Progman/WorkerW attachment (Win10 + Win11 24H2), monitors, DWM dark frame
├── src/monitor.rs      # Fullscreen game & battery auto-pause detector + process memory telemetry
├── src/protocol.rs     # Custom aether:// server with HTTP 206 byte-range video streaming
├── src/library.rs      # Local library manager, .aether ZIP pack/unpack & media importer
├── src/workshop.rs     # GitHub Workshop catalog client, URL installer & submission builder
├── src/builtins.rs     # 6 handcrafted zero-dependency WebGL/Canvas wallpapers
├── src/tray.rs         # Native Windows system tray menu & procedural icon
└── ui/                 # Obsidian Precision Studio UI (vanilla HTML/CSS/JS — zero Node.js build step)
```

---

## License

MIT License © 2026 **Fame Github**
