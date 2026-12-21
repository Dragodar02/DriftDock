<p align="center">
  <img src="assets/banner.jpg" alt="DriftDock — Seasonal Liquid Glass Dock & Atmosphere for Windows" width="100%" />
</p>

<h1 align="center">DriftDock</h1>

<p align="center">
  <strong>Universal seasonal Liquid Glass desktop dock &amp; Direct3D 11 atmospheric overlay for Windows 10/11.</strong>
</p>

<p align="center">
  <a href="https://github.com/Dragodar02/DriftDock/actions/workflows/ci.yml">
    <img src="https://github.com/Dragodar02/DriftDock/actions/workflows/ci.yml/badge.svg" alt="DriftDock CI" />
  </a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0284C7?style=flat-square&logo=windows&logoColor=white" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/Rust-Edition%202024-EA580C?style=flat-square&logo=rust&logoColor=white" alt="Rust Edition 2024" />
  <img src="https://img.shields.io/badge/FX%20Engine-3.6%20MB%20D3D11-0EA5E9?style=flat-square" alt="3.6 MB D3D11 FX Engine" />
  <img src="https://img.shields.io/badge/Languages-UK%20%C2%B7%20PL%20%C2%B7%20EN%20%C2%B7%20RU%20%C2%B7%20DE-38BDF8?style=flat-square" alt="5 Languages" />
  <img src="https://img.shields.io/badge/License-PolyForm%20Noncommercial%201.0-6366F1?style=flat-square" alt="PolyForm Noncommercial 1.0" />
  <a href="https://github.com/Dragodar02/DriftDock/releases/latest">
    <img src="https://img.shields.io/badge/Version-v1.4.0-10B981?style=flat-square" alt="v1.4.0" />
  </a>
</p>

<p align="center">
  <a href="#english">English</a> &nbsp;·&nbsp;
  <a href="#українська">Українська</a> &nbsp;·&nbsp;
  <a href="#quick-install-windows-10--11-x64">Quick Install</a> &nbsp;·&nbsp;
  <a href="#seasons--presets">Seasons</a> &nbsp;·&nbsp;
  <a href="#interactive-seasonal-mascots">Mascots</a> &nbsp;·&nbsp;
  <a href="#build-from-source">Build</a>
</p>

---

## English

**DriftDock** merges a native Rust macOS-style desktop dock & top menu bar with a lightweight **3.6 MB** Direct3D 11 seasonal atmosphere engine — all configured through one visual Settings window and one right-click menu.

No personal icon packs required: DriftDock applies a **universal seasonal Liquid Glass & icon tile tint** that automatically harmonizes *any* user's installed Windows apps, paired with optional reversible **Winter Glass-Gold** cursors.

<p align="center">
  <img src="assets/demo.gif" alt="DriftDock 4-Season Live Demo — Winter Santa, Autumn Fox, Spring Sakura Cat, Summer Umbrella Frog" width="92%" />
</p>

### Seasons & Presets

| Season | Particles | Interactive Mascot | Dock Glass & Tint | Top Decor & Night Sky |
| :--- | :--- | :--- | :--- | :--- |
| ❄️ **Winter** | Snow + window & dock drifts | 🎅 **Santa Claus** | `LiquidGlass` · `#7DD3FC` | Warm glass-gold garland + Night Aurora + NY countdown |
| 🍂 **Autumn** | Falling maple & oak leaves | 🦊 **Ginger Fox** | `Frosted` · `#F59E0B` | Warm amber & maple lanterns |
| 🌸 **Spring** | Floating cherry blossoms | 🐱 **Sakura Cat** | `LiquidGlass` · `#F9A8D4` | Soft sakura blossom lights |
| 🌧️ **Summer** | Gentle atmospheric rain | 🐸 **Umbrella Frog** | `Clear` · `#38BDF8` | Drifting golden **evening fireflies** (after 20:00) |
| ⚪ **Off** | Disabled | None | `Auto` · Original icons | Zero FX GPU overhead (Dock only) |
| ✨ **Custom JSON** | Any mix | Any mascot | Any material & `#RRGGBB` | Save, copy, share & import `.json` presets |

### Key Highlights

- **Live Weather Sync:** Streams real-world weather from the Dock's built-in `muelle-weather` widget over `Local\DriftDockBridge_v1` — automatically switching to snow when it snows outside, rain when it rains, or clear-night Aurora.
- **Auto-Season by Calendar:** Optional one-click toggle that automatically transitions between Winter, Spring, Summer, and Autumn by calendar month.
- **Zero-Latency Dock ↔ FX Synchronization:** Lock-free seqlock shared memory streams exact resting Dock geometry, hover magnification waves, top menu bar bounds, weather state, and live settings hot-reload between `driftdock.exe` and `driftdock-fx.exe`. Runs standalone too — automatically falls back to the native Windows Taskbar.
- **Primary Display Only FX (`primaryMonitorOnly`):** Optional live toggle to show atmospheric effects exclusively on your primary monitor, keeping secondary displays clean and cutting multi-monitor GPU usage.
- **Santa Giant Snowball Roll & Magic Stars:** At top sprint speed, Santa transforms into a growing rolling snowball that physically scoops up dock snow before bursting into flying snow clods, accompanied by occasional twinkling holiday stars behind him.
- **Adaptive Seasonal Liquid Glass Settings & Screenshot Toggle:** The Settings window dynamically shifts its ambient aurora, glass cards, refractive active tabs, and animated hero banner to match your active season — plus includes a live **Show in screenshots & screen share** toggle (`SetWindowDisplayAffinity` hot-reload without restart).
- **Quick Pause Hotkey (`Ctrl+Alt+P`):** Instantly pause or resume atmospheric effects from any window using native Win32 `RegisterHotKey` — zero hooks, anti-cheat safe.
- **Built-in Game & 3D Render Auto-Pause (`Autopilot`):** Automatically pauses GPU effects in DirectX/Vulkan fullscreen apps, competitive games (`cs2`, `VALORANT`, `r5apex`, etc.), and heavy 3D/DCC tools (`blender`, `maya`, `UnrealEditor`, `ZBrush`, `Adobe Substance 3D Painter`, `toolbag`, `Adobe Premiere Pro`) to free **100% GPU/VRAM**. Zero DLL injection, zero global hooks, zero elevated services. Editable process lists right in Settings.
- **Fast & Ultra-Light:** Slim **3.6 MB** FX binary, persistent DXBC shader cache (`~0.20s` warm start), pre-seeded frame-1 particles, and smart **30↔120 FPS** pacing.
- **5 Complete Flagship Languages (+ Windows Auto):** **Українська (`uk`)**, **Polski (`pl`)**, **English (`en`)**, **Русский (`ru`)**, **Deutsch (`de`)** across Dock, Search, FX overlay, and Settings GUI.
- **Optional Reversible Winter Cursors:** Enabling **Winter Glass-Gold** cursors automatically backs up your current Windows cursor scheme to `%APPDATA%\DriftDock\cursors-backup.json` and restores it cleanly in 1 click when turned off or uninstalled.

### Interactive Seasonal Mascots

In **Settings → Seasons & FX**, select a season and adjust mascot size (65–150%), movement speed (50–160%) and glow colors. Changes apply while DriftDock runs. Santa has separate controls for speech, rolling snowballs and sleigh flights.

Switching away from snow clears the white layer from the glass while keeping fallen petals and leaves. Turn off **Live Weather Sync** to keep precipitation tied to your selected season.

In **Character**, filter by season or search for a name in English or Ukrainian. Select a card and use **Preview** to see a short animation in Settings. **Apply** pins that character across seasons. **Random daily** selects one character per UTC day. **Seasonal rotation** alternates between the preset character and its seasonal companion each UTC day, featuring Boo throughout October on the autumn preset. **By season** keeps existing preset choices. **By season** follows the preset, **Take turns** rotates on a shared 1–1440 minute clock, and **Off** hides the mascot. Expand the skill list to disable individual actions. **Play skill now** requests a one-time action while FX is running and the dock is visible.

![Character picker in Ukrainian](assets/screenshots/characters-nine.png)

| Character | Actions |
|---|---|
| Santa · 21 | Cookie, milk, nap, scroll, campfire, snowball, gaming, guitar, juggling, snow angel, fishing, music, snowman, snowball roll, Hopak, disco, breakdance, dab, flip, wiggle, wave |
| Ginger Fox · 11 | Walk, rest, wave jump, petting, dance, burrow, leaf hunt, mushrooms, tail spin, stalk, autumn nap |
| Umbrella Frog · 11 | Walk, rest, wave jump, petting, dance, puddles, bug hunt, umbrella flight, chorus, leaf boat, rainbow |
| Sakura Cat · 11 | Walk, rest, wave jump, petting, dance, petal catch, mock icon, sunbeam, laser, box, moonlight concert |
| Pingo · winter · 11 | Belly slide, ice fishing, snow fight, scarf train, high dive, happy feet, snow wall, snowdrift, shiver, gull, iceberg nap |
| Bristle · autumn · 11 | Apples, rolling ball, leaf pile, mushroom, rain shelter, sneeze, firefly, chestnut, stash, shadow, nap |
| Buzz · spring · 11 | Pollination, figure eight, glass bounce, nectar, dodge, daisy, fly duel, shower, waggle dance, grooming, spiral |
| Chami · summer · 11 | Colour match, butterfly, eyes, sunglasses, climb, invisible, ice cream, dance, surf, rainbow, lamp |
| Boo · autumn · 11 | Peek, trail, scare, hide, lantern, candy, frost, bat, twins, book, nap |

Chami's colour match samples nine nearby pixels once at the start of the skill and retains only a palette index. Disable this skill to skip sampling. Run `driftdock-fx.exe --test-season-frames` for a separate, windowless GPU check. It uses synthetic geometry and no desktop samples, writing 55 premultiplied BGRA frames under the system temporary directory in `DriftDock-frame-test-<pid>`.

Regenerate props with `node packaging/export_season_scenes.mjs`. For an isolated visual test run `./packaging/Test-FxSmoke.ps1 -Seconds 180 -Warmup 15 -TestDock bottom -ShowSkills all -Settings '{"active":{"mascot":"fox","particleMode":"none"}}'`. The test writes transparent FX frames next to the temporary profile. Use `left` or `right` to simulate a side dock.

| Action | Reaction |
| :--- | :--- |
| **Hover over Dock icons** | Mascot rides and jumps off the magnification wave |
| **Click** mascot | Joyful jump & celebratory dance |
| **Double-click** mascot | Launches firework burst (and sleigh flight across top menu bar for Santa) |
| **Brush cursor** back & forth over mascot | Cozy petting reaction with heart icon |
| **`Alt + Click`** (or **`Ctrl + Click`** on empty desktop/dock) | Throws a parabolic snowball in Winter — Santa dodges, catches a splat, or retaliates! |
| **Play music** (Spotify / YouTube / browser) | Detects active Windows media playback and boosts dancing / music vibes |

### Quick Install (Windows 10 / 11 x64)

Before extracting, download the matching `.zip.sha256` file from the same release. In PowerShell, from the download folder, run the following check and stop if it fails.

```powershell
$zip = 'DriftDock-v1.4.0-win64.zip'
$expected = (Get-Content -LiteralPath "$zip.sha256" -Raw).Trim().Split(' ')[0]
if ($expected -notmatch '^[a-f0-9]{64}$' -or (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) {
    throw 'ZIP checksum mismatch'
}
```

1. Extract **`DriftDock-v1.4.0-win64.zip`** to a new folder. Published versions are available under [Releases](https://github.com/Dragodar02/DriftDock/releases).
2. Double-click **`Install.bat`** (no Administrator privileges required).
   - Installs into `%LOCALAPPDATA%\Programs\DriftDock`.
   - Registers an instant user-level Logon Scheduled Task (no 15–20s Windows `Run` startup delay).
   - Creates Start Menu shortcuts (`DriftDock` and `DriftDock Settings`).
3. Right-click the Dock → **DriftDock Season** to switch seasons in 1 click, or open **DriftDock Settings → Seasons & FX** to customize everything.
4. To uninstall cleanly (restoring backed-up cursors and removing autostart), run **`Uninstall.bat`**.

### Release notifications

Settings → System → Check for updates is on by default. When you open Settings or the Dock schedules a background check, Settings requests public metadata from `https://api.github.com/repos/Dragodar02/DriftDock/releases/latest`. Both paths share a single attempt per 24 hours, including failed attempts. The only application-specific header is `User-Agent: DriftDock/<version>`. No tokens, personal information or settings are sent. Turn this off in Settings to stop requests.

Drafts and prereleases are ignored. Settings announces a newer stable version once. Its **Download** button remains available under System and opens the GitHub release page in your browser. Nothing is downloaded or installed automatically. Connection failures are silent.

### FX diagnostics

Autopilot can pause FX during fullscreen D3D, games and rendering applications. Use Settings → Seasons & FX to configure the process lists. Covered displays stop drawing after a short fade. The Dock and FX logs rotate under `%LOCALAPPDATA%\DriftDock\logs`. Malformed settings are copied to a numbered `.corrupt` backup before defaults are restored.

After building FX, run `.\packaging\Test-FxSmoke.ps1 -Measure -Warmup 12` in PowerShell on an interactive Windows desktop. The script starts a separate instance with a temporary profile, checks the adapter and three seconds of process lifetime, waits for a clean exit and checks the FX log. It leaves the log in the reported temporary folder. CPU is process time divided by wall time and logical processor count. The GPU reading is the mean of the busiest 3D engine for that PID at each sample. Integer counters may round small loads to zero.

### Architecture

```text
DriftDock/
├── crates/
│   ├── driftdock-ipc/       # Lock-free seqlock shared-memory bridge (v2), presets, weather sync, autopilot, cursors
│   ├── muelle-{config,core,shell,search,weather}/
│   └── snowhush-{core,locales}/   # Optional depth-ai & multiplayer features available via Cargo flags
├── apps/
│   ├── dock/                # driftdock.exe — Dock, top Menu Bar, Search, Weather bridge & Season menu
│   ├── fx/                  # driftdock-fx.exe (3.6 MB) — D3D11 particles, 9 mascots, garland, fireflies, Autopilot
│   └── settings/            # driftdock-settings.exe — React + TypeScript + Tauri visual Settings GUI
├── assets/
│   ├── banner.jpg           # Hero banner & Social Preview
│   ├── demo.gif             # 4-season animated showcase
│   └── cursors/winter/      # Universal translucent Winter Glass-Gold cursors (13 files)
└── packaging/               # Install/Uninstall scripts, mascot generator, sample presets, Release packager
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

# 3. Build slim FX engine binary (~3.6 MB)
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

**DriftDock** — універсальний сезонний док у стилі **Liquid Glass** та легкий **3.6 MB** Direct3D 11 GPU-оверлей атмосфери для Windows 10/11, де панель, верхнє меню, частинки, сезонні маскоти, погода й автопауза працюють як єдина система.

Не потребує персональних паків іконок: **універсальне сезонне тонування Liquid Glass** автоматично підлаштовує іконки *будь-яких* встановлених програм під обрану пору року.

### Головні можливості v1.4.0

- **Рух персонажів.** У розділі «Сезони та ефекти» можна змінювати розмір (65–150 %), швидкість (50–160 %) і колір сяйва. Персонажі рухаються вздовж краю скла й реагують на збільшення іконок. Для Діда Мороза окремо вмикаються репліки, перекати та польоти на санях.
- **Зміна сезону.** Після переходу зі снігу на дощ, пелюстки або листя сніг на панелі зникає. Щоб опади завжди відповідали вибраному сезону, вимкніть «Погода за вікном».

- **Снігова куля Діда Мороза + магічні зірочки на фоні:** розганяючись на максимальній швидкості по доку, Дід Мороз перетворюється на снігову кульку, реально збирає сніг із панелі й росте, а під кінець лопається з розльотом снігу навколо; на фоні періодично мерехтять святкові зірочки.
- **Тільки на основному екрані (`primaryMonitorOnly`):** перемикач у налаштуваннях, що прибирає сніг, замети й ялинку з додаткових моніторів (економить GPU й тримає другий екран повністю чистим).

- **Адаптивний Liquid Glass інтерфейс налаштувань + перемикач для скріншотів:** вікно налаштувань підлаштовує своє сяйво, скляні картки й живий сезонний Hero-банер під активний сезон; у 1 клік вмикається видимість снігу/ефектів на скріншотах (Lightshot, Snipping Tool, OBS, Discord).

- **4 живі сезони + 4 інтерактивні маскоти + власні JSON-пресети:**
  - ❄️ **Зима** — сніг, Дід Мороз (сніжки, сани, сцени), гірлянда, нічна Aurora, відлік до Нового року;
  - 🍂 **Осінь** — кленове листя, руда **Лисичка**, теплі бурштинові ліхтарики;
  - 🌸 **Весна** — пелюстки сакури, **Сакура-Котик**, ніжні рожеві ліхтарики;
  - 🌧️ **Літо** — легкий дощ, **Жабка під парасолькою**, золотисті вечірні світлячки після 20:00.
- **Синхронізація з реальною погодою (`Live Weather Sync`):** автоматично вмикає сніг, дощ або ясну ніч з Aurora за реальним прогнозом віджета погоди доку.
- **Авто-сезон за календарем (`Auto by Date`):** сам перемикає сезон за поточним місяцем.
- **Швидка пауза (`Ctrl+Alt+P`):** нативний Win32-хоткей ставить/знімає паузу ефектів із будь-якого вікна (без хуків — безпечно для античитів).
- **Вбудована автопауза для ігор і 3D-рендеру (`Autopilot`):** автоматично призупиняє ефекти в іграх (`CS2`, `Valorant`, `Apex`) і 3D-софті (`Blender`, `Maya`, `Unreal Engine`, `ZBrush`, `Substance Painter`, `Marmoset Toolbag`), віддаючи 100% GPU/VRAM.
- **Ультралегкий і швидкий:** `driftdock-fx.exe` усього **3.6 MB**, дисковий кеш шейдерів DXBC (`~0.20 с`), розумний адаптивний **30↔120 FPS**.
- **5 повноцінних мов:** Українська, Польська, Англійська, Російська, Німецька (+ автовизначення Windows) у всіх компонентах та в GUI налаштувань.

### Оновлення

У розділі «Система» можна вимкнути «Перевіряти оновлення». За замовчуванням Settings перевіряє публічні релізи GitHub щонайбільше раз за 24 години, навіть за повторного запуску. Із даних застосунку передається лише версія в User-Agent. Нову стабільну версію показуємо один раз. Кнопка «Завантажити» відкриває сторінку релізу. Автоматичного завантаження та встановлення немає.

### Встановлення за 1 клік

Завантажте також файл `.zip.sha256`, який лежить поруч із ZIP. До розпакування звірте контрольну суму за прикладом PowerShell у розділі Quick Install. Якщо суми різняться, не запускайте інсталятор.

1. Розпакуйте **`DriftDock-v1.4.0-win64.zip`** в окрему папку. Опубліковані версії є в розділі [Releases](https://github.com/Dragodar02/DriftDock/releases).
2. Запустіть **`Install.bat`** (права адміністратора не потрібні).
3. ПКМ по панелі → **Сезон DriftDock** або відкрийте **Налаштування → Сезони та ефекти**.
4. Повне видалення з відновленням курсорів і автозапуску — запуск **`Uninstall.bat`**.
