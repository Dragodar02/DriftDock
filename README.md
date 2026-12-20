<p align="center">
  <img src="assets/banner.jpg" alt="DriftDock — Seasonal Liquid Glass Dock & Atmosphere for Windows" width="100%" />
</p>

<h1 align="center">DriftDock</h1>

<p align="center">
  <strong>Universal seasonal Liquid Glass desktop dock &amp; Direct3D 11 atmospheric overlay for Windows 10/11.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0284C7?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/Rust-Edition%202024-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust Edition 2024" />
  <img src="https://img.shields.io/badge/Renderer-Direct3D%2011-0EA5E9?style=flat-square" alt="Direct3D 11" />
  <img src="https://img.shields.io/badge/Languages-UK%20%C2%B7%20PL%20%C2%B7%20EN%20%C2%B7%20RU%20%C2%B7%20DE-38BDF8?style=flat-square" alt="5 Languages" />
  <img src="https://img.shields.io/badge/License-PolyForm%20Noncommercial%201.0-6366F1?style=flat-square" alt="PolyForm Noncommercial 1.0" />
  <img src="https://img.shields.io/badge/Release-v1.0.0-10B981?style=flat-square" alt="v1.0.0" />
</p>

<p align="center">
  <a href="#english">English</a> &nbsp;·&nbsp;
  <a href="#українська">Українська</a> &nbsp;·&nbsp;
  <a href="#quick-install-windows-10--11-x64">Quick Install</a> &nbsp;·&nbsp;
  <a href="#seasons--presets">Seasons</a> &nbsp;·&nbsp;
  <a href="#interactive-winter-mascot">Interactive Mascot</a> &nbsp;·&nbsp;
  <a href="#build-from-source">Build</a>
</p>

---

## English

**DriftDock** merges a native Rust macOS-style desktop dock & top menu bar with a synchronized Direct3D 11 seasonal atmosphere engine — all configured through one visual Settings window and one right-click menu.

No personal icon packs required: DriftDock applies a **universal seasonal Liquid Glass & icon tile tint** that automatically harmonizes *any* user's installed Windows apps, paired with optional reversible **Winter Glass-Gold** cursors.

### Seasons & Presets

| Season | Particles | Dock Glass | Universal Icon Tint | Extras |
| :--- | :--- | :--- | :--- | :--- |
| ❄️ **Winter** | Falling snow + window & dock drifts | `LiquidGlass` | `#7DD3FC` Ice Cyan | Interactive Santa, top garland, night Aurora, NY countdown |
| 🍂 **Autumn** | Drifting maple & oak leaves | `Frosted` | `#F59E0B` Warm Amber | Window & dock leaf accumulation |
| 🌸 **Spring** | Floating cherry blossoms | `LiquidGlass` | `#F9A8D4` Sakura Pink | Gentle drifting petals |
| 🌧️ **Summer** | Light atmospheric rain | `Clear` | `#38BDF8` Sky Blue | Clean glass & rain splashes |
| ⚪ **Off** | Disabled | `Auto` | Original icons | Zero FX GPU overhead (Dock only) |
| ✨ **Custom JSON** | Any mix | Any material | Any `#RRGGBB` | Save, copy, share & import `.json` presets |

### Key Highlights

- **Zero-Latency Dock ↔ FX Synchronization:** Lock-free seqlock shared memory (`Local\DriftDockBridge_v1`) streams exact resting Dock geometry, hover magnification waves, top menu bar bounds, and live settings hot-reload between `driftdock.exe` and `driftdock-fx.exe`. Runs standalone too — automatically falls back to the native Windows Taskbar if the dock isn't active.
- **Built-in Game & 3D Render Auto-Pause (`Autopilot`):** Automatically pauses GPU effects in DirectX/Vulkan fullscreen apps, competitive games (`cs2`, `VALORANT`, `r5apex`, etc.), and heavy 3D/DCC tools (`blender`, `maya`, `UnrealEditor`, `ZBrush`, `Adobe Substance 3D Painter`, `toolbag`, `Adobe Premiere Pro`) to free **100% GPU/VRAM**. **Anti-cheat safe:** zero DLL injection, zero global mouse hooks, zero elevated services. Editable right in Settings.
- **Instant Startup & Adaptive FPS:** Persistent DXBC shader cache (`~0.20s` warm start), pre-seeded particles on frame 1, and smart **30↔120 FPS** pacing (full refresh rate during interaction, power-saving throttle while idle).
- **5 Complete Flagship Languages (+ Windows Auto):** **Українська (`uk`)**, **Polski (`pl`)**, **English (`en`)**, **Русский (`ru`)**, **Deutsch (`de`)** across the Dock, Search, FX overlay, and Settings GUI.
- **Optional Reversible Winter Cursors:** Enabling **Winter Glass-Gold** cursors automatically backs up your current Windows cursor scheme to `%APPDATA%\DriftDock\cursors-backup.json` and restores it cleanly in 1 click when turned off or uninstalled.

### Interactive Winter Mascot

| Action | Reaction |
| :--- | :--- |
| **Click** Santa | Joyful jump & dance animation |
| **Double-click** Santa | Launches mini firework / reindeer sleigh flight across the top menu bar |
| **Brush cursor** back & forth over Santa | Cozy petting / tickle reaction |
| **`Alt + Click`** (or **`Ctrl + Click`** on empty desktop / dock) | Throws a parabolic snowball — Santa dodges, catches a splat, or retaliates! |
| **Play music** (Spotify / YouTube / browser) | Detects active Windows media playback and boosts dance / guitar / breakdance routines |

### Quick Install (Windows 10 / 11 x64)

1. Download **`DriftDock-v1.0.0-win64.zip`** from [**Releases**](../../releases/latest) and extract it.
2. Double-click **`Install.bat`** (no Administrator privileges required).
   - Installs into `%LOCALAPPDATA%\Programs\DriftDock`.
   - Registers an instant user-level Logon Scheduled Task (avoids Windows' 15–20s `Run` startup delay).
   - Creates Start Menu shortcuts (`DriftDock` and `DriftDock Settings`).
3. Right-click the Dock → **DriftDock Season** to switch seasons in 1 click, or open **DriftDock Settings → Seasons & FX** to customize every detail.
4. To uninstall cleanly (restoring backed-up cursors and removing autostart), run **`Uninstall.bat`**.

### Architecture

```text
DriftDock/
├── crates/
│   ├── driftdock-ipc/       # Lock-free seqlock shared-memory bridge, presets, autopilot config, cursor helper
│   ├── muelle-{config,core,shell,search,weather}/
│   └── snowhush-{core,depth,locales,net}/
├── apps/
│   ├── dock/                # driftdock.exe — Dock, top Menu Bar, Search, Season menu & IPC writer
│   ├── fx/                  # driftdock-fx.exe — D3D11 seasonal particles, mascot, garland, Aurora & Autopilot
│   └── settings/            # driftdock-settings.exe — React + TypeScript + Tauri visual Settings GUI
├── assets/
│   ├── banner.jpg           # Project hero banner
│   └── cursors/winter/      # Universal translucent Winter Glass-Gold cursors (13 files)
└── packaging/               # Install/Uninstall scripts, sample season JSONs, Release packager
```

### Build from Source

Prerequisites: **Rust (Edition 2024 / 1.85+)**, **Node.js 20+ (`npm`)**, Windows 10/11 SDK.

```powershell
# 1. Build Settings frontend
cd apps\settings
npm install --no-audit --no-fund
npm run build
cd ..\..

# 2. Build Dock & Settings binaries
cargo build --release -p muelle -p muelle-settings

# 3. Build FX engine binary
cd apps\fx
cargo build --release
cd ..\..

# 4. Assemble release ZIP + SHA256
powershell -ExecutionPolicy Bypass -File packaging\Build-Release.ps1
```

### Credits & Licensing

DriftDock builds upon two outstanding open-source Windows projects:

- **[Muelle](https://github.com/crafter-station/Muelle)** — MIT License
- **[Snowhush](https://github.com/mbezruchko/Snowhush)** — PolyForm Noncommercial License 1.0.0 (`Required Notice: Copyright 2026 Mykhailo Bezruchko`)

Because the combined distribution includes modules derived from Snowhush, **DriftDock** is distributed under the **PolyForm Noncommercial License 1.0.0** (free for personal, educational, and non-commercial use). See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full details.

---

## Українська

**DriftDock** — універсальний сезонний док у стилі **Liquid Glass** та GPU-оверлей атмосфери для Windows 10/11, де панель, верхнє меню, частинки, інтерактивний маскот та автопауза працюють як єдина система.

Не потребує персональних паків іконок: **універсальне сезонне тонування Liquid Glass** автоматично підлаштовує іконки *будь-яких* встановлених програм під обрану пору року.

### Головні можливості

- **4 вбудовані сезони + власні JSON-пресети:** **Зима** (сніг, Дід Мороз, гірлянда під верхньою панеллю, нічне північне сяйво після 22:00, відлік до Нового року), **Осінь** (листя), **Весна** (сакура), **Літо** (дощ) або **Вимкнено** — плюс збереження й імпорт власних пресетів у JSON.
- **Синхронізація Док ↔ Ефекти без затримок:** спільна пам'ять Windows (`Local\DriftDockBridge_v1`) передає точні координати панелі, хвилю збільшення іконок при наведенні та межі верхнього меню.
- **Інтерактивний Дід Мороз:** клік — стрибок і танець, подвійний клік — салют/сани на верхню панель, поводити курсором — погладити, **`Alt+Клік`** або **`Ctrl+Клік`** по столу/доку — кинути сніжку (ухиляється, отримує вліплення або кидає у відповідь!).
- **Вбудована автопауза для ігор і 3D-рендеру (`Autopilot`):** автоматично ставить ефекти на паузу в іграх (`CS2`, `Valorant`, `Apex` тощо) і 3D-софті (`Blender`, `Maya`, `Unreal Engine`, `ZBrush`, `Substance Painter`, `Marmoset Toolbag`), віддаючи 100% GPU/VRAM. Жодних хуків — безпечно для античитів.
- **Швидкий старт та економія GPU:** дисковий кеш шейдерів DXBC (`~0.20 с`), миттєвий сніг із 1-го кадру й розумний адаптивний **30↔120 FPS**.
- **5 повноцінних мов:** Українська, Польська, Англійська, Російська, Німецька (+ автовизначення Windows) у всіх компонентах та в GUI налаштувань.
- **Опціональні зимові курсори:** автоматично зберігають бекап ваших курсорів Windows перед увімкненням і чисто повертають їх при вимкненні або видаленні.

### Встановлення за 1 клік

1. Завантажте **`DriftDock-v1.0.0-win64.zip`** із розділу [**Releases**](../../releases/latest) і розпакуйте.
2. Запустіть **`Install.bat`** (права адміністратора не потрібні).
3. Натисніть ПКМ по панелі → **Сезон DriftDock** або відкрийте **Налаштування → Сезони та ефекти**, щоб змінити будь-який параметр.
4. Повне видалення з відновленням курсорів і автозапуску — запуск **`Uninstall.bat`**.
