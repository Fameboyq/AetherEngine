# AetherEngine Community Workshop — Creator Submission Guide

AetherEngine features a 100% open, zero-paywall Community Workshop powered directly by GitHub.

## Package Format (`.aether`)

A `.aether` file is a standard ZIP archive containing:

```text
my-wallpaper.aether
├── manifest.json     # Wallpaper metadata (name, author, type, entry, tags, resolution, fps)
├── thumb.jpg         # 16:9 preview thumbnail (jpg, png, or svg)
└── video.mp4         # Entry asset (video.mp4 / video.webm / shader.glsl / index.html)
```

You don't need to build this manually — open **Create & Share** inside AetherEngine, pick your video/shader/HTML, capture a thumbnail, and click **Build & Export `.aether`**.

## How to Publish to the Official Workshop

1. Export your `.aether` file from AetherEngine's **Create** tab.
2. Upload the `.aether` file to a GitHub Release on your own repo (or attach it to a Workshop Submission issue).
3. Click **Publish to GitHub Workshop** inside AetherEngine (or open a Pull Request adding your entry to `workshop/catalog.json`).
4. Once merged, your wallpaper appears automatically for every AetherEngine user worldwide!
