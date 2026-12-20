# Changelog

All notable changes to **DriftDock** are documented in this file.

## [1.0.0] — Initial Public Release

### Added
- **Unified Seasonal Dock + Atmosphere Architecture (`DriftDock`)**
  - Lock-free seqlock Windows shared-memory IPC bridge (`driftdock-ipc`, `Local\DriftDockBridge_v1`) synchronizing exact Dock bounds, hover magnification waves, top Menu Bar geometry, and instant settings hot-reload between `driftdock.exe` and `driftdock-fx.exe`.
  - Automatic fallback to the native Windows Taskbar (`Shell_TrayWnd`) if `driftdock-fx.exe` is run standalone.
- **4 Built-in Seasons + Custom JSON Presets**
  - **Winter** (Snow + interactive Santa mascot + top garland + night Aurora + New Year countdown + Liquid Glass `#7DD3FC` universal icon tint).
  - **Autumn** (Falling maple/oak leaves + Frosted glass + warm amber `#F59E0B` tint).
  - **Spring** (Cherry blossoms + Liquid Glass + sakura pink `#F9A8D4` tint).
  - **Summer** (Light summer rain + Clear glass + sky blue `#38BDF8` tint).
  - **Off** (Clean Dock only, zero overlay GPU overhead).
  - Save, apply, export, and import user-authored custom season presets in JSON (`%APPDATA%\DriftDock\seasons\*.json`).
- **Full Settings GUI (`Seasons & FX` Tab) + 5 Flagship Languages**
  - Complete native translations in **Українська (`uk`)**, **Polski (`pl`)**, **English (`en`)**, **Русский (`ru`)**, and **Deutsch (`de`)** across the Dock, Search, FX overlay, and Settings GUI (plus automatic Windows language detection).
  - Visual season selector, particle intensity/behavior controls, mascot & atmosphere toggles, universal Dock glass & icon tint color picker, optional reversible Winter Glass-Gold cursor pack switcher, and custom preset JSON manager.
- **Built-in Game & 3D Render Auto-Pause (`Autopilot`)**
  - Automatically pauses atmospheric rendering when DirectX/Vulkan fullscreen apps, games, or 3D/DCC tools (Blender, Maya, Unreal Engine, ZBrush, Substance Painter, Marmoset Toolbag, Premiere Pro, etc.) are running — freeing 100% GPU/VRAM with zero process hooks (anti-cheat safe).
- **Performance & Interactivity**
  - Disk-cached DXBC shaders (`~0.20s` warm startup) + instant pre-seeded snowfall.
  - Adaptive 30↔120 FPS pacing (silky smooth when interacting, low GPU draw while idle).
  - Interactive Santa mascot: click to jump/dance, double-click for fireworks/sleigh, cursor scratch/petting, and `Alt+Click` / `Ctrl+Click` snowball fight with dodge, splat, and retaliation.
- **1-Click Windows User Installer & Uninstaller**
  - Installs to `%LOCALAPPDATA%\Programs\DriftDock` without Admin privileges, registers instant Logon Scheduled Task autostart, and restores backed-up Windows cursors cleanly on uninstall.
