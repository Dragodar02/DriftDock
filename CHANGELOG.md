# Changelog

All notable changes to **DriftDock** are documented in this file.

## Unreleased

- Check GitHub for stable DriftDock releases at most once a day. Downloads require an explicit browser action.
- Copy system details with GPU and DPI without including user paths, app lists or locations.
- Preserve corrupt preferences before resetting them, collect rotating logs under DriftDock and avoid refreshing FX every second after a profile restore.
- Recover seasonal effects when a native frame timer fails or the renderer stalls: bounded waits, a lightweight progress watchdog, preserved manual pause, and limited automatic restarts.

## [1.3.0] — Santa Giant Snowball Roll, Twinkling Star Aura & Primary-Display-Only FX

### Added
- **Santa Giant Rolling Snowball & Explosive Pop:** When Santa accelerates to maximum sprint speed along the dock (or in his move rotation / 2nd click), he transforms into a growing, rotating packed-snow sphere (complete with spinning Santa hat pom-pom and boots poking out), physically **scoops up settled dock snow** as it rolls and swells, forms glowing frost cracks, and **pops into a 360° fountain of flying snow clods** while Santa pops out spinning!
- **Twinkling Holiday Stars Backdrop (`santaAuraFragment`):** Occasional soft magical halo and 10 crisp 4-point twinkling holiday stars (gold, ice cyan, starlight white, aurora lilac) animate smoothly behind Santa during dances, snowball charge/pop bursts, fireworks, and cozy ambient moments.
- **Primary Display Only FX Toggle (`primaryMonitorOnly`):** Live hot-reload switch in **Seasons & FX** to restrict snow, drifts, tree, and mascot overlays strictly to your main monitor — leaving secondary displays completely clean and cutting multi-monitor GPU/RAM load in half.

## [1.2.0] — Adaptive Seasonal Liquid Glass Settings & Screenshot Capture Toggle

### Added
- **Adaptive Seasonal Liquid Glass Settings UI:** Redesigned Settings window with a live seasonal Liquid Glass hero banner (animated GPU particles, quick FX & Screenshots pills), seasonal aurora ambience across sidebar & content pane matching the active season (Winter cyan, Autumn amber, Spring sakura, Summer sky), glass-sheen cards, and refractive gradient active tabs.
- **Screenshots & Screen Recording Toggle (`showInScreenshots`):** Live `SetWindowDisplayAffinity` switch in **Seasons & FX** (and Hero Banner) to show or hide snow, mascots, and garland in Lightshot, Snipping Tool, OBS, and Discord screen sharing without restarting.

## [1.1.0] — Seasons Alive, Live Weather Sync & Slim Engine

### Added
- **4 Seasonal Pixel-Art Mascots:** Every built-in season now ships with its own interactive pixel-art dock mascot that walks along the Dock, jumps over icon magnification waves, dances to music, and reacts to clicks, double-click fireworks, and cursor petting:
  - ❄️ **Winter:** Santa Claus (snowball fight, sleigh flights, cozy scenes, snowman buddy)
  - 🍂 **Autumn:** Ginger Fox (`fox_atlas.bin`)
  - 🌸 **Spring:** Sakura Cat (`cat_atlas.bin`)
  - 🌧️ **Summer:** Umbrella Frog (`frog_atlas.bin`)
- **Seasonal Top Decor & Night Sky:** Top menu-bar garland now shifts palette per season (Winter glass-gold, Autumn warm amber/maple lanterns, Spring sakura blossom lights, Summer glowing lanterns), and Summer unlocks drifting golden **evening fireflies** after 20:00.
- **Live Weather Sync:** Streams real-world weather conditions from the Dock's built-in `muelle-weather` module over `Local\DriftDockBridge_v1` (v2) to automatically match falling snow, rain, or clear-night Aurora to the weather outside.
- **Auto-Season by Calendar:** Optional toggle that automatically selects Winter / Spring / Summer / Autumn based on the current month.
- **Quick Pause Global Hotkey (`Ctrl+Alt+P`):** Toggleable native Win32 `RegisterHotKey` shortcut to instantly pause or resume atmospheric effects from any window — zero hooks, 100% anti-cheat safe.
- **Animated Live Demo & CI Status Badge** in `README.md`.

### Changed & Optimized
- **~80%+ Smaller FX Engine (`driftdock-fx.exe`):** Moved optional AI depth (`snowhush-depth` / `candle`) and P2P multiplayer (`snowhush-net` / `iroh`) crates behind optional Cargo features (`depth-ai`, `multiplayer`), dramatically cutting binary size, release ZIP weight, and compile times.
- **Clean Repository Hygiene:** Removed unused legacy upstream winget manifests and signing scripts.
- **Faster GitHub Actions CI:** Added `Swatinem/rust-cache@v2` caching and automated release packaging workflow.

## [1.0.0] — Initial Public Release

### Added
- Unified seasonal Dock + Direct3D 11 atmospheric overlay synchronized over lock-free shared memory (`driftdock-ipc`).
- 4 built-in seasons (`Winter`, `Autumn`, `Spring`, `Summer`, `Off`) + Custom JSON presets.
- Full Settings GUI (`Seasons & FX` tab) in 5 flagship languages (`uk`, `pl`, `en`, `ru`, `de`).
- Built-in Game & 3D Render Auto-Pause (`Autopilot`), DXBC shader cache (`~0.20s`), adaptive 30↔120 FPS, reversible Winter Glass-Gold cursors, and 1-click user installer/uninstaller.
