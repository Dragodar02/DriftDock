# DriftDock 1.4.0 • macOS

> **Етап 9B** · [Локальні зміни, результати та приймання на Mac](macos-parity.md). Решта цієї сторінки описує етап 8 і його публічний передреліз.
>
> **Stage 9B** · [Local parity branch and Mac acceptance checklist (Ukrainian)](macos-parity.md). The sections below describe stage 8 and the published prerelease. The local branch adds seasonal Metal passes, pinning and drag, search, opt-in weather and static wallpaper depth, widgets, local playback and on-demand previews. Native verification remains open.

**UA** · Етап 8 від `38f2fd5` · **експериментальний порт**. GitHub Actions на `macos-26-arm64` зібрав універсальний `DriftDock.dmg` з коміту `a067fc6` (запуск 51797557074). Роботу застосунку на живому Mac ще не перевірено. Підпису Developer ID і нотаризації немає.

**EN** · Stage 8 based on `38f2fd5` · **experimental port**. GitHub Actions on `macos-26-arm64` built a universal `DriftDock.dmg` from commit `a067fc6` (run 51797557074). The app has not been tried on a physical Mac yet. It has no Developer ID signature and is not notarized.

[Аудит залежностей / Dependency audit](macos-port-audit.md)

## Що реалізовано

- Окремий шлях macOS у Tauri 2. Процес Settings тримає застосунок у пам’яті. AppKit створює прозорий док знизу, ліворуч чи праворуч у доступній частині кожного екрана. Finder, Safari, Mail і Terminal доповнюються запущеними програмами в межах доступного місця. Остання кнопка відкриває налаштування.
- Лише кнопки приймають кліки. Скло й вікно Metal пропускають події миші. Координати обчислюються в пунктах, розмір буфера MetalKit адаптується до дисплея. Позиція дока спільна для всіх екранів. FX можна обмежити основним.
- Сніжинка в системному рядку меню відкриває Settings, паузу, Open at Login і вихід. Закриття вікна налаштувань залишає док на екрані. Ручна пауза зберігається під час перемикання Spaces і сну в межах сеансу. Автопауза оцінює покриття кожного екрана вікном, яке перекриває його центр. Рамки, діалоги й кілька дисплеїв можуть давати хибні спрацювання.
- Спільний Rust-код симуляції та планувальника, 8 сезонних персонажів по 11 дій і окремо Санта. У Settings є вибір сезону, інтенсивності, масштабу, швидкості, персонажа, ротації й запуску дій. UI українською або англійською за мовою системи. Системне меню англійською.
- Metal малює атласи, реквізит, тіні, сяйво, базовий сніг, листя, пелюстки й дощ. Локальні файли `settings.json`, `config.json` і кеш оновлень розташовано в `~/Library/Application Support/DriftDock`. Перевірка релізів використовує спільну логіку версій, автоматичного встановлення немає.

### Межі й дозволи

Системний Dock та верхній рядок macOS залишаються на місці. Окрему верхню панель Windows, повний набір її віджетів, закріплення й перетягування, мініатюри вікон, пошук, медіа та пристрої, синхронізацію погоди, шпалери, глибину, мережеві сцени і всі спеціальні HLSL-ефекти ще не відтворено. Накопичення опадів обмежено землею й нижнім доком. Хамі має палітру за часом доби. Немає системної заміни курсорів чи Windows-хуків. Доступність окремих дій залежить від контексту, зокрема сигнал музики не підключено.

Застосунок не просить Accessibility чи Screen Recording. Для запуску програм і оцінювання меж вікон код не читає їх вміст. Керування чужими вікнами через AX потребувало б Accessibility, вибір кольору з екрана потребував би Screen Recording. Автозапуск лише за вибором через [SMAppService](https://developer.apple.com/documentation/servicemanagement/smappservice). Якщо потрібне підтвердження, скористайтеся Login Items у System Settings. Вимикати захист macOS не потрібно.

## What is implemented

- A single Tauri 2 process serves the settings window and AppKit panels. Each screen gets a bottom, left or right dock inside its visible area. The first slots launch Finder, Safari, Mail and Terminal when present. Running apps fill the remaining space. The last button opens Settings. Only buttons receive clicks. Glass and FX ignore input.
- The system menu bar snowflake offers Settings, manual pause, Open at Login and Quit. Closing Settings hides the window. Space changes, screen reconfiguration and sleep are observed. MetalKit scales from points to backing pixels. Fullscreen detection checks the bounds of a normal window covering each display centre. Dialogs and borderless windows can fool this heuristic.
- The Metal adapter shares Rust simulation, motion and art for eight companions with eleven actions each, plus Santa. Implemented effects include sprites, props, glow, shadows, snow, leaves, blossom and rain. Settings supports calendar seasons, intensity, size, speed, rotation, action previews, primary display only and a release notice. Settings follows Ukrainian or English UI language. Menu items use English.
- Settings live in `~/Library/Application Support/DriftDock`. Login registration is opt-in. The host checks window bounds and never requests Accessibility or Screen Recording. AX control of other apps would require Accessibility. Desktop pixel sampling would require Screen Recording. Keep macOS security controls enabled.

### Remaining gaps

The native status item takes the place of the custom upper strip. Windows widget parity, manual pins and drag, window thumbnails, search, media and hardware integrations, Weather Sync, wallpaper, depth, network scenes and advanced HLSL effects remain outstanding. Accumulation covers ground and the bottom dock. Music-based triggers have no live input. Chameleon uses a time-based palette. System cursor replacement and Windows hooks stay on Windows. Apple's Dock is left intact.

## Встановлення з DMG / Install from the DMG

**UA**

1. Завантажте `DriftDock.dmg` з передрелізу [DriftDock macOS 1.4.0 (experimental)](https://github.com/Dragodar02/DriftDock/releases/tag/macos-1.4.0). Це публічне посилання, входити в GitHub не треба. Там лежить збірка з коміту `a067fc6`. Артефакти CI `DriftDock-universal` для завантаження потребують входу в GitHub і зберігаються 7 днів.
2. За бажанням звірте контрольну суму: `shasum -a 256 DriftDock.dmg`. Для збірки `a067fc6` вона дорівнює `99d5ffbe2f791ea91c72a8747d54dd3af7ae79bf73d9def9591ef5844d70688e`.
3. Відкрийте DMG і перетягніть `DriftDock.app` на `Applications`.
4. Потрібна macOS 13 або новіша, підходить і Intel, і Apple Silicon.
5. Застосунок не підписаний Developer ID і не нотаризований, тому під час першого запуску macOS його заблокує. На macOS 15 Sequoia і новіших пункт «Відкрити» через Control-click вже не обходить цю перевірку. Один раз відкрийте застосунок подвійним кліком, потім перейдіть у System Settings → Privacy & Security, прокрутіть до розділу Security і натисніть **Open Anyway**, підтвердіть паролем і ще раз натисніть **Open**. Кнопка доступна приблизно годину після заблокованого запуску. macOS запам'ятає виняток, а захист системи лишається ввімкненим. Вимикати Gatekeeper не потрібно.
6. Док з'являється на екрані, а сніжинка в рядку меню відкриває Settings, паузу, Open at Login і вихід.

**EN**

1. Download `DriftDock.dmg` from the prerelease [DriftDock macOS 1.4.0 (experimental)](https://github.com/Dragodar02/DriftDock/releases/tag/macos-1.4.0). The link is public and needs no GitHub login. It holds the build from commit `a067fc6`. The `DriftDock-universal` CI artifacts require a GitHub login to download and are kept for 7 days.
2. Optionally check the file with `shasum -a 256 DriftDock.dmg`. For build `a067fc6` the value is `99d5ffbe2f791ea91c72a8747d54dd3af7ae79bf73d9def9591ef5844d70688e`.
3. Open the DMG and drag `DriftDock.app` onto `Applications`.
4. macOS 13 or later is required, on Intel or Apple Silicon.
5. The app is not signed with a Developer ID and not notarized, so macOS blocks the first launch. On macOS 15 Sequoia and later, Control-click → Open no longer bypasses that check. Open the app once with a double-click, then go to System Settings → Privacy & Security, scroll to Security, click **Open Anyway**, confirm with your password and click **Open** again. The button stays available for about an hour after the blocked launch. macOS remembers the exception and keeps its protection on. There is no need to disable Gatekeeper.
6. The dock appears on screen. The snowflake in the menu bar opens Settings, pause, Open at Login and Quit.

## Збірка на Mac / Build on a Mac

Потрібні macOS 13+, Xcode з Metal Toolchain, стабільний Rust через rustup, Node 22 і npm. З кореня розпакованого коду або гілки виконайте команди нижче.

Use macOS 13+, Xcode with Metal Toolchain, stable Rust via rustup, Node 22 and npm. From the extracted source or checkout root run

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci --prefix apps/settings --no-audit --no-fund
bash packaging/macos.sh
```

| Результат / Output | Шлях / Path |
|---|---|
| Universal app | `target/universal-apple-darwin/release/bundle/macos/DriftDock.app` |
| Disk image | `target/macos/DriftDock.dmg` |
| Checksum | `target/macos/DriftDock.dmg.sha256` |

Скрипт перевіряє обидві архітектури через lipo і DMG через hdiutil. Підпис Developer ID і нотаризація не налаштовані. Перший запуск GitHub Actions потребує дозволеного Піко push гілки `codex/driftdock-macos`. Workflow не створює тегів або релізів. Він зберігає DMG та SHA-256 у CI на сім днів.

The script tests native code, checks both slices with lipo and verifies the image with hdiutil. Developer ID signing and notarization are not configured. The first GitHub Actions run requires Pico's approval to push `codex/driftdock-macos`. The workflow keeps a seven-day CI artifact and creates no tag or release.

## Перевірки / Verification

Windows release suites on 2026-12-25. Counts exclude filtered subprocess reruns and explicitly ignored tests.

| Suite | 38f2fd5 | macOS branch |
|---|---:|---:|
| Rust workspace including doctests | 890 | 890 |
| FX | 42 | 44 |
| snowhush-core | 85 | 85 |
| snowhush-net | 2 | 2 |
| snowhush-depth (build only) | 0 | 0 |
| Settings UI | 91 | 91 |
| **Passed** | **1110** | **1112** |

**Додаткові перевірки.** Чотири збої серед 49 окремо запущених Rust-тестів відтворилися на заново зібраній базі. Це вибір монітора, переміщення вказівника між прев’ю, меню програвача й прокрутка верхньої панелі. Код `apps/dock` не змінено. Залишилось 109 тестів зі статусом ignored, серед яких інтерактивні сценарії, допоміжні процеси й тести зі зміною стану системи. Три окремі тести інтерфейсу macOS із підставним IPC пройшли.

**Additional checks.** Of 158 ignored Rust tests on this branch, 49 were explicitly exercised. 45 passed, including the new CPU replay and live D3D11 test. The four failures below also failed when rebuilt from the baseline archive. No Windows Dock files changed. The other 109 ignored cases include interactive fixtures, child-process helpers, hardware probes and tests with system side effects. Three separate macOS UI tests using mocked IPC passed.

| Existing Windows Dock test | Observed on both builds |
|---|---|
| `native_window_display_changes_are_coalesced_and_minimized_windows_keep_their_display` | First display returned instead of second |
| `crossing_a_neighbor_icon_does_not_destroy_the_open_window_picker` | Picker lost the editor entry |
| `native_card_player_has_every_control_and_opens_the_library_under_itself` | Missing player menu |
| `native_popup_overflow_and_layout_changes_keep_input_in_sync` | Unexpected usage viewport at 1× |

The isolated FX smoke test passed on a standard run and a 12.3 s measured run (86.4 MiB RAM, 0.342% CPU, mean GPU 3D 0.7% across 10 samples). The first shorter measured run overran the smoke timer. A separate live composition test passed on two displays at simulated 96/120/144 DPI. Both displays physically ran at 96 DPI. These Windows numbers do not predict Mac performance.

- `cargo check` passed on Windows for both Darwin targets for `muelle-settings --bins --tests`, FX library, IPC, config and core. FX test metadata also compiled. The UI built with TypeScript and Vite. Cross-checking used Clang for the Objective-C exception helper only. The AppKit host is built with Xcode on Mac.
- The baseline D3D11 probe produced 88 BGRA frames at 800×480. All 88 matched the final Windows probe byte for byte. CPU replay of the Metal draw commands reached minimum weighted alpha IoU **0.9847** vs D3D11. It measures shape and opacity. Colour and GPU parity remain open.
- `apps/fx/tests/d3d11-800x480.bgra.gz` stores the frames in `CHARACTERS[1..]` order, skills 0–10. The macOS script decompresses the reference, runs CPU coverage and compiles MSL. With a Metal device it renders the same 88 scenes into BGRA textures and requires per-frame foreground mean absolute channel error below 12/255. Without a device it reports the GPU comparison as skipped.
- The workflow YAML and shell syntax were checked locally. The macOS workflow has never been run for this branch.

### Живе приймання / Mac acceptance still required

1. На Intel і Apple Silicon перевірити перший запуск, перезапуск, збереження вибору та вихід. Test both CPUs, reopen Settings, persist choices and quit.
2. Перевірити три позиції, кліки крізь проміжки й ефекти, 1×/2×, другий дисплей зліва, відключення монітора. Check all edges, click-through, mixed DPI, negative origins and unplugging.
3. Перевірити паузу в Spaces, fullscreen, після сну і при ручній паузі. Verify fullscreen, Spaces, sleep and manual pause independently.
4. На фізичному Mac виконати порівняння Metal, оглянути сезони, дії, рух і навантаження. Run GPU comparison, inspect motion, seasons and load on hardware.
5. За згодою перевірити ввімкнення й вимкнення Login Items після входу. With consent, verify opt-in login behavior and removal after signing back in.
