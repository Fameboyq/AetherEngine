<div align="center">

<img src="assets/icon.png" alt="AetherEngine Icon" width="84" />

# AetherEngine

**A 2.7 MB open-source live wallpaper engine & community workshop for Windows — written in Rust.**

[![Rust](https://img.shields.io/badge/Built%20with-Rust-09090B?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Windows 10/11](https://img.shields.io/badge/Windows-10%20%2F%2011%2024H2-09090B?style=flat-square&logo=windows&logoColor=white)](#)
[![Release](https://img.shields.io/github/v/release/Fameboyq/AetherEngine?style=flat-square&color=FAFAFA&labelColor=18181B)](https://github.com/Fameboyq/AetherEngine/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Fameboyq/AetherEngine/total?style=flat-square&color=22C55E&labelColor=18181B)](https://github.com/Fameboyq/AetherEngine/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-18181B?style=flat-square)](LICENSE)

<h3>
  <a href="https://github.com/Fameboyq/AetherEngine/releases/latest/download/AetherEngine.exe">⬇ Download AetherEngine.exe (2.7 MB · Single File · No Installer)</a>
</h3>

<br />

<img src="assets/demo.gif" alt="AetherEngine Demo — Live Shaders, 12 Themes, Open Workshop & 0% Game Auto-Pause" width="860" />

</div>

---

## Why AetherEngine?

Most live wallpaper tools either live behind paywalls, ship a 150–300 MB Chromium bundle, or break on **Windows 11 24H2** desktop window-hierarchy changes.

**AetherEngine** packs a native **Rust + Win32** desktop host, a frameless monochrome UI with **12 themes**, **6 built-in 60 FPS wallpapers**, and an **open GitHub-powered Community Workshop** into a **single ~2.7 MB portable `.exe`** — no installer, no background updater, no telemetry.

| | AetherEngine | Paid / Electron Alternatives |
|---|---|---|
| **Binary Size** | **~2.7 MB** single `.exe` | 150–400 MB+ installed |
| **License & Cost** | **Free & MIT Open Source** | Paid / Closed Source |
| **Windows 11 24H2** | **Dual-path `Progman`/`WorkerW`** | Often breaks after 24H2 |
| **Fullscreen Games** | **0% GPU/CPU** (instant auto-pause) | Manual rules / overhead |
| **4K Video Playback** | **Chunked `HTTP 206` byte-range stream** | Heavy RAM buffering |
| **Community Workshop** | **Open `.aether` packages on GitHub** | Platform-locked |

---

## Real Desktop Preview (Windows 11)

<div align="center">
  <img src="assets/desktop_screenshot.jpg" alt="AetherEngine running behind Windows 11 desktop icons" width="860" />
  <br />
  <sub><em>AetherEngine rendering <b>Solar Telemetry HUD</b> natively behind Windows 11 desktop icons and taskbar.</em></sub>
</div>

---

## Key Features

- **Single Portable `.exe` (~2.7 MB)** — UI, icons, shaders, and Workshop client are embedded directly into one native Rust binary.
- **Windows 10 & Windows 11 24H2 Native Attachment** — Handles both classic top-level `WorkerW` siblings and Windows 11 24H2's child `WorkerW` inside `Progman`, with multi-monitor targeting (`Primary`, specific display, or `Span All`).
- **4K Video, GLSL Shaders & Interactive HTML** — Hardware-accelerated `.mp4`, `.webm`, `.mkv`, `.gif`, Shadertoy-compatible GLSL shaders, and interactive HTML5/Canvas scenes with live desktop cursor forwarding.
- **Smart Auto-Pause & Battery Saver** — Detects exclusive DirectX/Vulkan fullscreen (`SHQueryUserNotificationState`) AND borderless fullscreen apps to freeze rendering (`0% GPU/CPU`) while gaming or on battery.
- **Open Community Workshop** — 12 ready-to-install `.aether` community packages live in [`workshop/catalog.json`](workshop/catalog.json), direct URL install, built-in **Creator Studio** (video frame thumbnail capture + live GLSL editor + `.aether` packer), and 1-click GitHub submission.
- **Frameless Studio UI + 12 Themes** — Default monochrome dark plus Catppuccin, Dracula, Tokyo Night, Vesper, Nord, Gruvbox Material, Everforest, Monokai, One Dark Pro, Solarized Dark, and Legacy Dark, plus instant **English / Русский** toggle.

---

## How It Works Under the Hood

1. **Windows 11 24H2 `WorkerW` Attachment ([`src/desktop.rs`](src/desktop.rs))**
   Sends `0x052C` to `Progman`, checks classic sibling `WorkerW` behind `SHELLDLL_DefView`, falls back to Windows 11 24H2's child `WorkerW` inside `Progman`, strips `WS_BORDER` / DWM borders (`DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`, `DWMNCRP_DISABLED`), and initializes WebView2 *before* `SetParent` to avoid cross-process COM deadlocks.
2. **Low-RAM 4K Video Streaming ([`src/protocol.rs`](src/protocol.rs))**
   A custom `aether://` protocol handler parses `HTTP Range` headers and returns `206 Partial Content` in 2 MB chunks directly from disk, enabling smooth looping/seeking of 4K videos without loading the file into RAM.
3. **Zero-Overhead Fullscreen Detector ([`src/monitor.rs`](src/monitor.rs))**
   Combines `SHQueryUserNotificationState` (`QUNS_RUNNING_D3D_FULL_SCREEN` / `QUNS_BUSY`) with borderless monitor-rect comparison and `GetSystemPowerStatus` to pause WebGL/video loops immediately.

---

## Build From Source

### Requirements
- Windows 10 or Windows 11 (WebView2 Runtime is built into Windows 11)
- [Rust (stable MSVC)](https://rustup.rs/) + Visual Studio C++ Build Tools

```powershell
git clone https://github.com/Fameboyq/AetherEngine.git
cd AetherEngine
cargo build --release
```

Output binary: `target/release/AetherEngine.exe`

---

## Contributing & Workshop Submissions

Want to add your live wallpaper to the built-in Workshop?
Open the **Create & Upload** tab inside AetherEngine to pack a `.aether` bundle, or check [`workshop/SUBMISSION_GUIDE.md`](workshop/SUBMISSION_GUIDE.md). Pull requests and stars are always welcome!

---

## License

MIT License © 2026 [Fameboyq](https://github.com/Fameboyq)
