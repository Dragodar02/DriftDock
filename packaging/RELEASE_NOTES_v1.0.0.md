# DriftDock v1.0.0 — Initial Public Release

A universal, seasonal **Liquid Glass desktop dock & GPU-accelerated atmospheric overlay** for Windows 10/11.

### Highlights

- **4 Built-in Seasons + Custom JSON Presets:** Switch in 1 click between **Winter** (Snow + interactive Santa + top garland + night Aurora + New Year countdown), **Autumn** (Falling leaves), **Spring** (Cherry blossoms), **Summer** (Light rain), **Off**, or save/import your own `.json` presets.
- **Universal Seasonal Dock Harmony:** Automatically applies matching `LiquidGlass` / `Frosted` / `Clear` surfaces and seasonal icon tile tinting to *any* user's installed Windows apps — zero personal icon packs required.
- **Zero-Latency Dock ↔ FX Synchronization:** Lock-free Windows shared-memory bridge (`Local\DriftDockBridge_v1`) streams exact Dock bounds, hover magnification waves, top Menu Bar geometry, and live settings hot-reload. Falls back to the native Windows Taskbar if run standalone.
- **Interactive Winter Mascot:** Click Santa to jump & dance, double-click for fireworks/sleigh, brush your cursor to pet him, or `Alt+Click` / `Ctrl+Click` on empty desktop/dock for a parabolic snowball fight.
- **Built-in Game & 3D Render Auto-Pause (`Autopilot`):** Automatically pauses atmospheric effects in fullscreen DirectX/Vulkan apps, games (CS2, Valorant, Apex, etc.), and 3D/DCC apps (Blender, Maya, Unreal Engine, ZBrush, Substance Painter, Marmoset Toolbag, Premiere Pro) to free 100% GPU/VRAM. Zero hooks — anti-cheat safe.
- **Fast & Lightweight:** Persistent DXBC shader cache (`~0.20s` warm startup), pre-seeded frame-1 particles, and adaptive **30↔120 FPS** pacing.
- **5 Complete Languages (+ Windows Auto):** Українська (`uk`), Polski (`pl`), English (`en`), Русский (`ru`), Deutsch (`de`) across Dock, Search, FX overlay, and Settings GUI.
- **Optional Reversible Winter Cursors:** Bundles translucent Winter Glass-Gold cursors with automatic backup & 1-click restore.

### Quick Install (Windows 10 / 11 x64)

1. Download **`DriftDock-v1.0.0-win64.zip`** below and extract it.
2. Double-click **`Install.bat`** (no Administrator privileges required).
3. Right-click the Dock → **DriftDock Season** or open **DriftDock Settings → Seasons & FX**.
4. Run **`Uninstall.bat`** at any time for a clean uninstall (restores cursors & removes autostart).

### Credits & License

Built on **[Muelle](https://github.com/crafter-station/Muelle)** (MIT) and **[Snowhush](https://github.com/mbezruchko/Snowhush)** (PolyForm Noncommercial 1.0.0, `Required Notice: Copyright 2026 Mykhailo Bezruchko`). Distributed under **PolyForm Noncommercial License 1.0.0** — free for personal, educational, and non-commercial use.
