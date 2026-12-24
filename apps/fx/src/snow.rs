use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, CreateWaitableTimerW, SetWaitableTimer, TIMER_ALL_ACCESS,
    WaitForMultipleObjects, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MB_ICONERROR, MB_OK, MSG, MessageBoxW, PM_REMOVE, PeekMessageW, PostMessageW,
    TranslateMessage, WM_CLOSE,
};
use windows::core::{HSTRING, PCWSTR, Result, w};

use driftdock_ipc::{BridgeReader, DriftDockSettings, ParticleMode, WEATHER_NONE, weather_override_mode};
use snowhush_core::geometry::V2;
use snowhush_core::halloween::Choice;
use snowhush_core::modes::Picked;
use snowhush_core::simulation::{Borrowed, Mapping, Mode, ScatterPiece, SnowSimulation, Stray};

use snowhush_core::text::tr;
use snowhush_core::wind::{self, Wind};

use crate::autopilot::Autopilot;
use crate::clicks;
use crate::desktop::{self, DesktopLayer};
use crate::fight;
use crate::halloween;
use crate::light::{Sky, Wallpapers};
use crate::log;
use crate::new_year;
use crate::picture::PictureSnow;
use crate::prefs::{self, Settings};
use crate::render::Gpu;
use crate::screen::{
    BACKDROP_CHANGED, Clock, DISPLAYS_CHANGED, FxFeatures, Monitor, PowerBudget, Screen, WALLPAPER_SET, dip_size, listen, monitors, walls,
    watch_media, watch_taskbar, watch_wallpaper,
};
use crate::tracker::{self, Tracker};
use snowhush_core::new_year as core_new_year;

/// A piece of the welcome window crumbling into snow, in physical screen pixels.
pub struct Piece {
    pub x: f32,
    pub y: f32,
    pub velocity: V2,
    pub color: [f32; 3],
}

pub enum Command {
    /// How much falls, 0 to 1.
    Intensity(f32),
    /// How opaque what falls is drawn, 0.1 to 1.
    FallingOpacity(f32),
    /// The wind set from the menu, and whether it wanders on its own instead.
    Wind {
        wind: Wind,
        random: bool,
    },
    Ground(bool),
    Melt(bool),
    SnowOnWindows(bool),
    BehindWindows(bool),
    OverFullScreen(bool),
    /// Every frame at the display's highest rate, or as fast as what moves needs.
    Performance(bool),
    BehindTaskbar(bool),
    /// Explorer started again, taking the desktop's wallpaper layer with it.
    ShellRestarted,
    ShowInScreenshots(bool),
    /// The snow settles on a selection dragged across the desktop too.
    Selection(bool),
    /// The snowball fight's room: open one, or copy its link again; join the one on the clipboard; leave it.
    FightInvite,
    FightJoin,
    FightLeave,
    /// Snowhush was opened with a link to a room: join it, leaving any other.
    FightLink(String),
    /// Accumulate's Wallpaper, and Deep Interaction: the snow lying in the wallpaper's picture, and the flakes falling
    /// into its depth.
    Wallpaper(bool),
    Depth(bool),
    /// Off while the screen is locked, asleep or the session is away.
    Active(bool),
    Scatter(Vec<Piece>),
    /// Starts the snowfall held back for the welcome window.
    ReleaseSnowfall,
    /// Blows all the snow away; when calm, for less motion, melts it where it lies instead.
    ClearSnow(bool),
    /// Halloween or the New Year turned on or off from the menu: turning one on turns the other off.
    Holidays {
        halloween: Choice,
        new_year: Choice,
    },
    /// Other kinds fall, once a gust has blown what is there away; when calm, for less motion, it melts where it
    /// lies instead. A kind only joining what falls starts at once.
    SwitchMode {
        picked: Picked,
        calm: bool,
    },
    /// Toggles manual pause via the safe global Win32 hotkey (`Ctrl+Alt+P`).
    ToggleManualPause,
    Quit,
}

/// Raw handles cross to the snow thread as numbers: the thread only waits on the event and posts to the window.
pub struct Links {
    pub wake: isize,
    pub controller: isize,
}

pub fn run(commands: Receiver<Command>, links: Links, settings: Settings) {
    if let Err(error) = run_loop(&commands, &links, settings) {
        log!("stopped: {error}");
        let text = HSTRING::from(format!("Snowhush couldn't start drawing snow.\n\n{error}"));
        unsafe {
            MessageBoxW(None, &text, w!("Snowhush"), MB_OK | MB_ICONERROR);
            let _ = PostMessageW(Some(HWND(links.controller as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

fn apply_driftdock_preset_to_settings(dd: &DriftDockSettings, weather_condition: u8, settings: &mut Settings) {
    let p = &dd.active;
    let effective_mode = if dd.weather_sync && p.particle_mode != ParticleMode::None && weather_condition != WEATHER_NONE {
        weather_override_mode(weather_condition, p.particle_mode)
    } else {
        p.particle_mode
    };
    let effective_intensity = if !dd.fx_enabled || effective_mode == ParticleMode::None {
        0
    } else if dd.weather_sync && effective_mode != p.particle_mode {
        p.intensity.clamp(35, 100)
    } else {
        p.intensity.min(100)
    };
    settings.intensity = effective_intensity;
    settings.ground = p.settle_ground;
    settings.melt = p.melt_snow;
    settings.snow_on_windows = p.snow_on_windows;
    settings.max_performance = !p.adaptive_fps;
    settings.show_in_screenshots = dd.show_in_screenshots;
    settings.primary_monitor_only = dd.primary_monitor_only;
    settings.picked.mixed = false;
    settings.picked.mode = match effective_mode {
        ParticleMode::Snow | ParticleMode::None => Mode::Snow,
        ParticleMode::Autumn => Mode::Autumn,
        ParticleMode::Blossom => Mode::Blossom,
        ParticleMode::Rain => Mode::Rain,
    };
}

fn run_loop(commands: &Receiver<Command>, links: &Links, mut settings: Settings) -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let mut dd_settings = driftdock_ipc::load_settings();
    let dd_path = driftdock_ipc::settings_path();
    let mut dd_mtime = std::fs::metadata(&dd_path).and_then(|m| m.modified()).ok();
    apply_driftdock_preset_to_settings(&dd_settings, WEATHER_NONE, &mut settings);
    let mut autopilot = Autopilot::new(dd_settings.autopilot.clone());
    let mut bridge_ctl = BridgeReader::open();
    let mut observed_revision = dd_settings.revision;
    let mut last_running = dd_settings.fx_enabled;
    let mut manual_paused = crate::watchdog::initially_paused();
    let mut last_weather_cond: u8 = WEATHER_NONE;

    let mut gpu = Gpu::new()?;
    log!("adapter: {}", gpu.adapter);
    let _listener = listen()?;
    let mut layer = settings.behind_windows.then(find_layer).flatten();
    // The displays whose taskbar a full-screen app the snow shows over has put away, and since when each display has
    // been seen that way or not.
    let mut full_screen: HashSet<String> = HashSet::new();
    let mut full_screen_seen: HashMap<String, (bool, i64)> = HashMap::new();
    // The snow of displays whose overlay the device was lost in the middle of making, kept for the next device.
    let mut stranded: HashMap<String, SnowSimulation> = HashMap::new();
    let mut screens = sync_screens(&gpu, &settings, &full_screen, Vec::new(), &mut stranded, layer, false);
    let mut fx = FxFeatures::from_settings(&dd_settings);
    let timer = unsafe {
        CreateWaitableTimerExW(None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)
            .or_else(|_| CreateWaitableTimerW(None, false, PCWSTR::null()))?
    };
    let wake = HANDLE(links.wake as _);
    let mut clock = Clock::new();
    let started = Clock::now();
    // While the graphics card is lost: when to try making a new device, and how long to wait after that if it fails.
    let mut recover_at: Option<i64> = None;
    let mut backoff = clock.frequency;
    // How long a failed frame waits before the overlays are made again: nothing at first, longer each time the frames
    // after a recovery fail too, so a failure that a new device doesn't cure isn't retried on every frame.
    let mut pause = 0;
    let mut active = true;
    let mut budget = PowerBudget::Full;
    let mut spooky = halloween::shows(&settings);
    let mut festive = new_year::shows(&settings);
    let mut sky = Sky::now(spooky);
    log!("holiday: {:?}, wallpaper depth {}, snowball fight {}", new_year::holiday(&settings), settings.depth, settings.fights());
    let wallpapers = Wallpapers::new().inspect_err(|error| log!("wallpapers unavailable: {error}")).ok();
    // When the snow in the wallpapers was last looked after: each display's made or let go as wanted, and how much of it
    // lies kept for the next run.
    let mut pictures_at = 0;
    let mut picture_kept_at = 0;
    // The desktop's wallpaper layer the snow in the wallpapers goes into, found when it is first wanted.
    let mut picture_layer: Option<DesktopLayer> = None;
    // The snowball fight's room, while this player is in one.
    let mut room = snowhush_core::snowman::room::Room::default();
    let mut opening: Option<fight::Opening> = None;
    let mut room_shown = 0;
    let mut chores_at = 0;
    let mut light_at = 0;
    let mut displays_changed_at = None;
    let mut desktop_logged = String::new();
    let mut stats = Stats::new(started);
    let mut tracker = Tracker::new();
    // The display each window's snow lies on, as of the last window list.
    let mut owners = HashMap::new();
    watch_taskbar(links.wake);
    watch_wallpaper(links.wake);
    watch_media();
    // When to look at the wallpaper again, after its key changed: Explorer may name the new one a moment later.
    let mut backdrop_again: Vec<i64> = Vec::new();

    loop {
        crate::watchdog::progress();
        screens.iter().filter(|screen| screen.under_taskbar()).for_each(Screen::raise);
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::ToggleManualPause => {
                    manual_paused = !manual_paused;
                    crate::watchdog::manual_pause(manual_paused);
                    log!("hotkey (Ctrl+Alt+P): {}", if manual_paused { "PAUSED" } else { "RESUMED" });
                    let now = Clock::now();
                    let running_now = active && dd_settings.fx_enabled && !autopilot.is_paused() && !manual_paused;
                    if running_now != last_running {
                        last_running = running_now;
                        for screen in &mut screens {
                            screen.set_covered(&gpu, !running_now);
                            if running_now {
                                screen.resume();
                                screen.wake(now);
                            }
                        }
                    }
                }
                Command::Quit => return Ok(()),
                Command::Intensity(intensity) => {
                    settings.intensity = (intensity * 100.0).round() as u32;
                    let now = Clock::now();
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.set_intensity(intensity);
                        screen.wake(now);
                    });
                }
                Command::FallingOpacity(opacity) => {
                    settings.opacity = (opacity * 100.0).round() as u32;
                    screens.iter_mut().for_each(|screen| screen.simulation.falling_opacity = opacity);
                }
                Command::Wind { wind, random } => {
                    settings.wind = wind;
                    settings.wind_random = random;
                    let blowing = blowing(&settings);
                    let now = Clock::now();
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.set_wind(blowing);
                        screen.wake(now);
                    });
                }
                Command::Ground(on) => {
                    settings.ground = on;
                    let accumulates = settings.accumulates();
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.ground_settles = on;
                        screen.simulation.accumulates = accumulates;
                    });
                }
                Command::Melt(on) => {
                    settings.melt = on;
                    screens.iter_mut().for_each(|screen| screen.simulation.thaws = on);
                }
                Command::SnowOnWindows(on) => {
                    settings.snow_on_windows = on;
                    let accumulates = settings.accumulates();
                    screens.iter_mut().for_each(|screen| screen.simulation.accumulates = accumulates);
                    if !on {
                        screens.iter_mut().for_each(Screen::drop_window_snow);
                    }
                }
                Command::BehindWindows(on) => {
                    settings.behind_windows = on;
                    layer = on.then(find_layer).flatten();
                    screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, true);
                    light_at = 0;
                }
                Command::OverFullScreen(on) => {
                    settings.over_full_screen = on;
                    if !on && !full_screen.is_empty() {
                        full_screen.clear();
                        screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, false);
                        light_at = 0;
                    }
                }
                Command::Wallpaper(on) => {
                    settings.wallpaper = on;
                    let accumulates = settings.accumulates();
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.accumulates = accumulates;
                        screen.simulation.picture_frost = on;
                    });
                    pictures_at = 0;
                }
                Command::Depth(on) => {
                    settings.depth = on;
                    screens.iter_mut().for_each(|screen| screen.simulation.picture_depth = on);
                    pictures_at = 0;
                }
                Command::FightInvite => match &room.invite {
                    Some(invite) => fight::copy(&snowhush_core::snowman::room::link(invite)),
                    None => opening = Some(fight::open(&mut room, None)),
                },
                Command::FightJoin => {
                    if let Some(text) = fight::pasted().filter(|text| snowhush_core::snowman::room::holds_invite(text)) {
                        opening = Some(fight::open(&mut room, Some(text)));
                    }
                }
                Command::FightLeave => {
                    opening = None;
                    fight::leave(&mut room);
                }
                Command::FightLink(link) => {
                    if !settings.fights() {
                        log!("fight: a link to a room, with the fight off");
                    } else if snowhush_core::snowman::room::holds_invite(&link) {
                        if room.state != snowhush_core::snowman::room::State::None {
                            fight::leave(&mut room);
                        }
                        opening = Some(fight::open(&mut room, Some(link)));
                    }
                }
                Command::Selection(on) => {
                    settings.selection = on;
                    if !on {
                        tracker.drop_marquee();
                    }
                }
                Command::Performance(max) => {
                    settings.max_performance = max;
                    screens.iter_mut().for_each(|screen| screen.max_rate = max);
                }
                Command::BehindTaskbar(on) => {
                    settings.behind_taskbar = on;
                    screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, true);
                    light_at = 0;
                }
                Command::ShellRestarted => {
                    if settings.behind_windows {
                        layer = find_layer();
                        screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, true);
                        light_at = 0;
                    }
                }
                Command::ShowInScreenshots(on) => {
                    settings.show_in_screenshots = on;
                    screens.iter().for_each(|screen| screen.show_in_screenshots(on));
                }
                Command::Scatter(pieces) => {
                    let Some(first) = pieces.first() else { continue };
                    let index = screens.iter().position(|screen| screen.contains(first.x, first.y)).unwrap_or(0);
                    let Some(screen) = screens.get_mut(index) else { continue };
                    let local: Vec<ScatterPiece> = pieces
                        .iter()
                        .map(|piece| ScatterPiece { position: screen.local(piece.x, piece.y), velocity: piece.velocity, color: piece.color })
                        .collect();
                    screen.simulation.scatter(&local);
                    screen.wake(Clock::now());
                }
                Command::ReleaseSnowfall => {
                    settings.welcomed = true;
                    screens.iter_mut().for_each(|screen| screen.simulation.set_snowfall_held(false));
                }
                Command::ClearSnow(calm) => {
                    let direction = screens.first().map_or(-1.0, |screen| screen.simulation.breeze_direction());
                    screens.iter_mut().for_each(|screen| screen.simulation.blow_away(direction, calm));
                }
                Command::Holidays { halloween, new_year } => {
                    settings.halloween = halloween;
                    settings.new_year = new_year;
                    chores_at = 0;
                    light_at = 0;
                }
                Command::SwitchMode { picked, calm } => {
                    settings.picked = picked;
                    light_at = 0;
                    let modes = settings.picked.modes();
                    let direction = screens.first().map_or(-1.0, |screen| screen.simulation.breeze_direction());
                    let now = Clock::now();
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.switch_modes(&modes, direction, calm);
                        screen.wake(now);
                    });
                }
                Command::Active(on) => {
                    if on && !active {
                        screens.iter_mut().for_each(Screen::resume);
                    }
                    tracker::watch_shell_state(on);
                    active = on;
                    log!("active: {on}");
                }
            }
        }

        let mut message = MSG::default();
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        let mut now = Clock::now();
        if DISPLAYS_CHANGED.take() {
            displays_changed_at = Some(now);
        }
        // Display changes come in bursts; the layout is read once they settle.
        if let Some(changed_at) = displays_changed_at
            && clock.seconds(now - changed_at) > 0.4
        {
            displays_changed_at = None;
            if settings.behind_windows {
                layer = find_layer();
            }
            screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, false);
            clock.refresh();
            light_at = 0;
        }
        if BACKDROP_CHANGED.take() {
            light_at = 0;
        }
        if WALLPAPER_SET.swap(false, std::sync::atomic::Ordering::Relaxed) {
            light_at = 0;
            backdrop_again = vec![now + clock.frequency * 3 / 2, now + clock.frequency * 4];
        }
        if backdrop_again.first().is_some_and(|&at| now >= at) {
            backdrop_again.remove(0);
            light_at = 0;
        }

        if now >= chores_at {
            chores_at = now + clock.frequency;
            clock.refresh();
            if bridge_ctl.is_none() {
                bridge_ctl = BridgeReader::open();
            }
            let bridge_snap = bridge_ctl.as_ref().and_then(BridgeReader::read);
            if bridge_snap.is_some_and(|b| b.request_quit != 0) {
                log!("DriftDock dock requested clean exit");
                crate::watchdog::stop();
                unsafe {
                    let _ = PostMessageW(Some(HWND(links.controller as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
                }
                return Ok(());
            }
            let cur_weather = bridge_snap.map_or(WEATHER_NONE, |b| b.weather_condition);
            let weather_changed = dd_settings.weather_sync && cur_weather != last_weather_cond;
            let cur_mtime = std::fs::metadata(&dd_path).and_then(|m| m.modified()).ok();
            // A stale bridge can be ahead of a restored profile. Process each hint once,
            // otherwise every idle tick resets autopilot's poll timer and restarts the effects.
            let rev_bumped = bridge_snap.is_some_and(|b| {
                let changed = b.settings_rev != observed_revision && b.settings_rev > dd_settings.revision;
                observed_revision = b.settings_rev;
                changed && crate::smoke_seconds().is_none()
            });
            if FxFeatures::selected(&dd_settings)!=fx.mascot {
                fx=FxFeatures::from_settings(&dd_settings);
            }
            if cur_mtime != dd_mtime || rev_bumped || weather_changed {
                dd_mtime = cur_mtime;
                last_weather_cond = cur_weather;
                let fresh = driftdock_ipc::load_settings();
                let prev_mode = settings.picked.mode;
                let had_windows = settings.snow_on_windows;
                let prev_screenshots = settings.show_in_screenshots;
                let prev_primary_only = settings.primary_monitor_only;
                let hotkey_changed = fresh.pause_hotkey_enabled != dd_settings.pause_hotkey_enabled;
                dd_settings = fresh;
                apply_driftdock_preset_to_settings(&dd_settings, cur_weather, &mut settings);
                let mode_changed = settings.picked.mode != prev_mode;
                let screenshots_changed = settings.show_in_screenshots != prev_screenshots;
                let primary_only_changed = settings.primary_monitor_only != prev_primary_only;
                if hotkey_changed && crate::smoke_seconds().is_none() {
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(links.controller as _)),
                            crate::app::WM_SYNC_HOTKEY,
                            WPARAM(usize::from(dd_settings.pause_hotkey_enabled)),
                            LPARAM(0),
                        );
                    }
                }
                fx = FxFeatures::from_settings(&dd_settings);
                if primary_only_changed {
                    screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, false);
                    light_at = 0;
                }
                let modes = settings.picked.modes();
                let dir = screens.first().map_or(-1.0, |s| s.simulation.breeze_direction());
                let intensity = settings.intensity as f32 / 100.0;
                let tree_now = dd_settings.fx_enabled && new_year::shows(&settings);
                let tree_changed = tree_now != festive;
                festive = tree_now;
                let is_snow = settings.intensity > 0 && settings.picked.mode == Mode::Snow;
                for screen in &mut screens {
                    if had_windows && !settings.snow_on_windows {
                        screen.drop_window_snow();
                    }
                    screen.redraw_fx = true;
                    screen.max_rate = settings.max_performance;
                    screen.simulation.set_intensity(intensity);
                    screen.simulation.ground_settles = settings.ground;
                    screen.simulation.thaws = settings.melt;
                    screen.simulation.accumulates = settings.accumulates();
                    if screenshots_changed {
                        screen.show_in_screenshots(settings.show_in_screenshots);
                    }
                    if tree_changed || !is_snow {
                        screen.simulation.set_new_year(tree_now);
                    }
                    if mode_changed {
                        screen.simulation.switch_modes(&modes, dir, false);
                    }
                    if !is_snow {
                        screen.clear_dock_snow();
                    }
                    screen.wake(now);
                }
                autopilot.update_config(dd_settings.autopilot.clone());
                log!(
                    "season synced: {} (fx_enabled={}, mode={:?}, mascot={:?}, weather_sync={}, weather={})",
                    dd_settings.active_season,
                    dd_settings.fx_enabled,
                    settings.picked.mode,
                    dd_settings.active.mascot,
                    dd_settings.weather_sync,
                    cur_weather
                );
            }
            if let Some((paused, reason)) = autopilot.poll() {
                log!("autopilot: {} ({reason})", if paused { "PAUSED" } else { "RESUMED" });
            }
            let running_now = active && dd_settings.fx_enabled && !autopilot.is_paused() && !manual_paused;
            if running_now != last_running {
                last_running = running_now;
                if running_now {
                    for screen in &mut screens {
                        screen.set_covered(&gpu, false);
                        screen.resume();
                        screen.wake(now);
                    }
                } else {
                    for screen in &mut screens {
                        screen.set_covered(&gpu, true);
                    }
                }
            }
            if recover_at.is_none()
                && let Err(reason) = gpu.removed()
            {
                log!("graphics device lost: {reason}");
                recover_at = Some(now);
            }
            // In case a display change went unannounced.
            let current = active_monitors(&settings, over_taskbar(&settings, &screens), &full_screen);
            if current.len() != screens.len() || screens.iter().any(|screen| !current.contains(&screen.monitor)) {
                DISPLAYS_CHANGED.set(true);
            }
            let next = power_budget();
            if next != budget {
                budget = next;
                log!("power: {budget:?}");
                let density = if budget == PowerBudget::Saver { 0.75 } else { 1.0 };
                screens.iter_mut().for_each(|screen| screen.simulation.set_density(density));
            }
            // Behind windows, a SetWindowPos every second on every monitor's child overlay restacks them under the
            // icons and the desktop layer blinks — often on one display, then another. Raise only when the
            // wallpaper layer's children change (a live wallpaper landing on top, Explorer rebuilding, …).
            if settings.behind_windows {
                let tree = desktop::tree();
                if tree != desktop_logged {
                    log!("desktop: {tree}");
                    desktop_logged = tree;
                    screens.iter().for_each(Screen::raise);
                }
            } else {
                screens.iter().for_each(Screen::raise);
            }
            // Behind windows, the overlays live inside Explorer's windows and vanish when it restarts; until the
            // wallpaper layer is found they wait on top of everything instead.
            if settings.behind_windows && (layer.is_none() || screens.iter().any(|screen| !screen.alive())) {
                let found = find_layer();
                if found.is_some() || screens.iter().any(|screen| !screen.alive()) {
                    layer = found;
                    screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, true);
                    light_at = 0;
                }
            }
            if now >= light_at {
                light_at = now + clock.frequency * 60;
                let (on, tree) = (halloween::shows(&settings), new_year::shows(&settings));
                if on != spooky || tree != festive {
                    spooky = on;
                    festive = tree;
                    log!("holiday: {:?}", new_year::holiday(&settings));
                    screens.iter_mut().for_each(|screen| {
                        screen.simulation.set_halloween(on);
                        screen.simulation.set_new_year(tree);
                        screen.wake(now);
                    });
                }
                sky = Sky::now(spooky);
                if let Some(wallpapers) = &wallpapers {
                    screens.iter_mut().for_each(|screen| screen.update_backdrop(wallpapers, &gpu));
                }
            }
        }

        if now >= pictures_at {
            pictures_at = now + clock.frequency;
            follow_pictures(&gpu, &settings, &mut screens, &mut picture_layer, wallpapers.as_ref());
            if now >= picture_kept_at {
                picture_kept_at = now + clock.frequency * 60;
                if let Some(level) = screens.iter().find(|screen| screen.picture.is_some()).map(|screen| screen.simulation.picture_level()) {
                    let kept = (level * 1000.0).round() as u32;
                    if kept.abs_diff(settings.picture_level) >= 20 {
                        settings.picture_level = kept;
                        settings.save();
                    }
                }
            }
        }

        let running = active && dd_settings.fx_enabled && !autopilot.is_paused() && !manual_paused;
        if running {
            // A drag starting is drawn right away instead of at the next calm frame.
            if tracker.take_started_moving() && settings.snow_on_windows {
                screens.iter_mut().for_each(|screen| screen.wake(now));
            }
            // The desktop's rubber band moves with the pointer, so it is drawn right away too.
            if settings.snow_on_windows && settings.selection && tracker.follow_marquee() {
                screens.iter_mut().for_each(|screen| screen.wake(now));
            }
            tracker.set_displays(screens.iter().map(|screen| (screen.monitor.name.as_str(), screen.monitor.rect, screen.monitor.bounds)));
            if screens.iter().any(|screen| screen.next_due <= now + clock.tolerance()) && tracker.refresh(&clock, now) {
                if tracker.animating() {
                    screens.iter_mut().for_each(|screen| screen.wake(now));
                }
                if settings.snow_on_windows {
                    hand_over(&mut screens, &mut owners, &tracker, now);
                }
            }
            // Behind the windows the snow still settles on them: what lies on a window's top edge is above it, in plain view.
            let windows = settings.snow_on_windows.then_some(&tracker);
            lend(&mut screens, windows, now + clock.tolerance());
            let time = (clock.seconds(now - started) % 1000.0) as f32;
            let lending: Vec<bool> = (0..screens.len())
                .map(|index| {
                    screens[index].behind_windows()
                        && windows.is_some_and(|tracker| tracker.hides(&screens[index].monitor.rect) && lends(&screens, index, tracker))
                })
                .collect();
            let mut lost = false;
            let mut drawn = false;
            let mut released = false;
            let mut reshaped = false;
            // The New Year's countdown and midnight by the clock, and how often rockets go up.
            let (celebration, rockets) = if festive {
                let local = new_year::now();
                (core_new_year::celebration(local, clock.seconds(now - started)), core_new_year::fireworks_per_minute(local))
            } else {
                (None, 0.0)
            };
            // Left to wander, the wind blows alike on every display.
            let wandering = settings.wind_random.then(wind::wandering_now);
            for (index, screen) in
                screens.iter_mut().enumerate().filter(|(_, screen)| recover_at.is_none() && screen.next_due <= now + clock.tolerance())
            {
                // Also covers screens recreated after a display or graphics device change.
                screen.fx_features = fx;
                screen.simulation.celebration = celebration;
                if let Some(wind) = wandering {
                    screen.simulation.set_wind(wind);
                }
                screen.simulation.fireworks_per_minute = rockets;
                let in_front = tracker.covering(&screen.monitor.bounds);
                // Shown over a full-screen app, the snow reaches down to the bottom of the display while the app has put
                // the taskbar away, so the drift lies along the bottom instead of over a taskbar no longer there; a
                // change counts once it has lasted, as the app goes full screen or comes out of it in a few steps.
                if settings.over_full_screen && !settings.behind_windows {
                    let wanted = in_front.is_some();
                    match full_screen_seen.get(&screen.monitor.name) {
                        Some(&(state, _)) if state == wanted => {}
                        _ => {
                            full_screen_seen.insert(screen.monitor.name.clone(), (wanted, now));
                        }
                    }
                    if let Some(&(state, since)) = full_screen_seen.get(&screen.monitor.name)
                        && state != full_screen.contains(&screen.monitor.name)
                        && clock.seconds(now - since) > 0.3
                    {
                        log!("{} {}", screen.monitor.name, if state { "taskbar put away by a full-screen app" } else { "taskbar back" });
                        if state {
                            full_screen.insert(screen.monitor.name.clone());
                        } else {
                            full_screen.remove(&screen.monitor.name);
                        }
                        reshaped = true;
                    }
                }
                let covering = if settings.over_full_screen { None } else { in_front };
                if covering.is_some() != screen.covered() {
                    log!("{} {}", screen.monitor.name, covering.map_or("uncovered".to_string(), |class| format!("covered by {class}")));
                    screen.set_covered(&gpu, covering.is_some());
                }
                if screen.hidden() {
                    screen.next_due = now + clock.frequency / 4;
                    continue;
                }
                // Behind windows, the snow waits while one hides all of it, looking again soon enough to carry on
                // before a window being restored uncovers much. A display lending a window's snow to another keeps
                // it following the window.
                if screen.behind_windows() && !lending[index] && tracker.hides(&screen.monitor.rect) {
                    screen.resume();
                    screen.next_due = now + clock.frequency / 10;
                    continue;
                }
                let began = Clock::now();
                match screen.frame(&gpu, &clock, now, budget, sky, time, windows) {
                    Ok(drew) => {
                        drawn = true;
                        stats.frame(drew, Clock::now() - began, screen.simulation.sprite_count());
                        released |= screen.simulation.take_snowfall_released();
                    }
                    Err(error) => {
                        log!("frame failed: {error}");
                        lost = true;
                    }
                }
            }
            pass_snow(&mut screens, &tracker, now);
            let seconds = clock.seconds(now - started);
            let fighting = settings.fights();
            // The room: going on opening it once the site has answered, what the network said, the throws others made.
            if let Some(waiting) = &opening
                && fight::go_on(waiting, &mut room)
            {
                opening = None;
            }
            let me = room.me().map(str::to_string);
            for (from, at) in fight::listen(&mut room, seconds) {
                if let Some(me) = &me {
                    screens.iter_mut().for_each(|screen| screen.thrown(&from, &at, me));
                }
            }
            room.tick(seconds);
            if room.version != room_shown {
                room_shown = room.version;
                fight::show(&room);
            }
            let hint = if settings.fight_throws < 3 { tr("fight.hint.ctrl") } else { "" };
            for screen in &mut screens {
                screen.tick_picture(&gpu, settings.wallpaper, fighting, &mut room, hint, seconds);
                for hit in screen.take_hits() {
                    fight::throw_at(&hit);
                }
            }
            for point in clicks::take() {
                if screens.iter_mut().any(|screen| screen.click_picture(point, seconds)) && settings.fight_throws < 3 {
                    settings.fight_throws += 1;
                    prefs::keep_fight_throws(settings.fight_throws);
                }
            }
            clicks::follow(screens.iter().filter(|screen| screen.fighting()).map(|screen| screen.monitor.bounds).collect(), links.wake as isize);
            // The first display the welcome window's snow reaches starts the snowfall on all of them.
            if released {
                settings.welcomed = true;
                screens.iter_mut().for_each(|screen| screen.simulation.set_snowfall_held(false));
            }
            if lost {
                recover_at = Some(now + pause);
            } else if reshaped {
                screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, false);
                light_at = 0;
            }
            if drawn && !lost {
                pause = 0;
            }
            now = Clock::now();
            stats.report(&clock, now, &mut tracker);
        } else {
            // No frame is scheduled while paused, so a normal fade would
            // leave the last frame (including snow) frozen on the desktop.
            for screen in &mut screens {
                screen.suspend(&gpu);
            }
        }

        // A new device keeps every display's snow: only the overlays are made again. Right after a driver update or a
        // reset one often can't be made for a while, so it is tried again later rather than given up on.
        if let Some(at) = recover_at
            && now >= at
        {
            match Gpu::new() {
                Ok(fresh) => {
                    log!("adapter: {}", fresh.adapter);
                    gpu = fresh;
                    screens = sync_screens(&gpu, &settings, &full_screen, screens, &mut stranded, layer, true);
                    light_at = 0;
                    recover_at = None;
                    backoff = clock.frequency;
                    pause = (pause * 2).clamp(clock.frequency, clock.frequency * 30);
                }
                Err(error) => {
                    log!("graphics device unavailable: {error}");
                    recover_at = Some(now + backoff);
                    backoff = (backoff * 2).min(clock.frequency * 30);
                }
            }
        }

        // Always run the housekeeping/Auto-Pause checks at least once per second,
        // even if the display is covered or a frame was scheduled far in the future.
        let frame_due = screens.iter().map(|screen| screen.next_due).min().filter(|_| running);
        let due = next_wake(chores_at, recover_at, frame_due);
        let wait = -(((due - now).max(0) as i128 * 10_000_000) / clock.frequency as i128) as i64;
        wait_for_tick(wake, timer, wait, 1_000);
    }
}

/// A scheduled frame or graphics recovery must never delay housekeeping.
fn next_wake(chores_at: i64, recover_at: Option<i64>, frame_due: Option<i64>) -> i64 {
    recover_at.or(frame_due).map_or(chores_at, |due| due.min(chores_at))
}

fn wait_for_tick(wake: HANDLE, timer: HANDLE, wait: i64, deadline_ms: u32) {
    use windows::Win32::Foundation::WAIT_FAILED;
    unsafe {
        // A timer can fail or stop signalling after a display/power transition.
        // Never wait forever: wake up and re-evaluate the live state.
        let armed = SetWaitableTimer(timer, &wait, 0, None, None, false).is_ok();
        if !armed || WaitForMultipleObjects(&[wake, timer], false, deadline_ms) == WAIT_FAILED {
            // Avoid a tight CPU loop even if both native wait handles fail.
            if WaitForSingleObject(wake, deadline_ms) == WAIT_FAILED {
                std::thread::sleep(std::time::Duration::from_millis(u64::from(deadline_ms)));
            }
        }
    }
}

#[cfg(test)]
mod wake_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn housekeeping_is_not_starved_by_a_late_frame_or_gpu_retry() {
        assert_eq!(next_wake(100, None, Some(1_000_000)), 100);
        assert_eq!(next_wake(100, Some(5_000), Some(50)), 100);
        assert_eq!(next_wake(100, Some(30), None), 30);
        assert_eq!(next_wake(100, None, Some(10)), 10);
        assert_eq!(next_wake(100, None, None), 100);
    }

    #[test]
    fn invalid_native_timer_does_not_block_forever() {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::CreateEventW;
        let wake = unsafe { CreateEventW(None, false, false, None) }.unwrap();
        let start = Instant::now();
        wait_for_tick(wake, HANDLE::default(), -10_000_000, 30);
        assert!(start.elapsed() < Duration::from_secs(1));
        unsafe { CloseHandle(wake).unwrap() };
    }
}

/// One overlay per display: new displays get snow, removed ones lose theirs, and a display that changed
/// size keeps its snow in a fresh overlay. `rebuild` gives every display a fresh overlay, as when the snow
/// moves behind windows or back.
/// Whether the overlays reach down over the taskbar: behind it, or while it rains, which runs down the taskbar as down a
/// window. Snow and leaves lie on its top edge. What falls is what the screens show, the switch to another kind
/// coming only once the gust has cleared the screen.
fn over_taskbar(settings: &Settings, screens: &[Screen]) -> bool {
    settings.behind_taskbar || screens.first().map_or(settings.picked.modes().contains(&Mode::Rain), |screen| screen.simulation.raining())
}

fn active_monitors(settings: &Settings, over: bool, full_screen: &HashSet<String>) -> Vec<Monitor> {
    let mut displays = monitors(over, full_screen);
    if settings.primary_monitor_only && displays.len() > 1 {
        let primary_idx = displays
            .iter()
            .position(|m| m.bounds.left == 0 && m.bounds.top == 0)
            .unwrap_or(0);
        displays = vec![displays.swap_remove(primary_idx)];
    }
    displays
}

fn sync_screens(
    gpu: &Gpu,
    settings: &Settings,
    full_screen: &HashSet<String>,
    mut current: Vec<Screen>,
    stranded: &mut HashMap<String, SnowSimulation>,
    layer: Option<DesktopLayer>,
    rebuild: bool,
) -> Vec<Screen> {
    // Overlays can't be made on a lost device: the displays keep their snow till a new one is.
    if gpu.removed().is_err() {
        return current;
    }
    let mut spare = std::mem::take(stranded);
    let mut result = Vec::new();
    let displays = active_monitors(settings, over_taskbar(settings, &current), full_screen);
    for monitor in displays.iter().cloned() {
        let kept = current.iter().position(|screen| screen.monitor.name == monitor.name);
        let simulation = match kept.map(|i| current.swap_remove(i)) {
            Some(screen) if screen.monitor == monitor && !rebuild && screen.behind_windows() == layer.is_some() => {
                result.push(screen);
                continue;
            }
            Some(screen) => {
                let mut simulation = screen.simulation;
                let (width, height) = dip_size(&monitor);
                // Reaching further down, as over a taskbar a full-screen app has put away, the drift falls from
                // where it lay onto the new bottom; stopping short again, what lay along the bottom is under the
                // taskbar. Everything else stays where it is on the screen.
                let drop = monitor.rect.bottom - screen.monitor.rect.bottom;
                let scale = monitor.dpi.max(96) as f32 / 96.0;
                if drop > 0 && monitor.rect.top == screen.monitor.rect.top {
                    simulation.lower_ground(width as f32, height as f32, drop as f32 / scale);
                } else if drop < 0 && monitor.rect.top == screen.monitor.rect.top {
                    simulation.raise_ground(width as f32, height as f32, -drop as f32 / scale);
                } else {
                    simulation.resize(width as f32, height as f32);
                }
                simulation
            }
            None => match spare.remove(&monitor.name) {
                Some(mut simulation) => {
                    let (width, height) = dip_size(&monitor);
                    simulation.resize(width as f32, height as f32);
                    simulation
                }
                None => new_simulation(&monitor, settings),
            },
        };
        log!("display {}: {:?}, {} dpi, {} Hz", monitor.name, monitor.rect, monitor.dpi, monitor.refresh);
        let name = monitor.name.clone();
        let screen = Screen::new(gpu, monitor.clone(), simulation, settings, layer).or_else(|(error, simulation)| {
            // Snow that can't go behind windows stays on top of them rather than vanishing.
            if layer.is_none() {
                return Err((error, simulation));
            }
            log!("overlay behind windows failed: {error}");
            Screen::new(gpu, monitor, simulation, settings, None)
        });
        match screen {
            Ok(screen) => result.push(screen),
            Err((error, simulation)) => {
                log!("overlay failed: {error}");
                if gpu.removed().is_err() {
                    stranded.insert(name, simulation);
                }
            }
        }
    }
    for screen in &mut result {
        let walls = walls(&screen.monitor, &displays);
        screen.simulation.walls = walls;
        screen.simulation.neighbours = (!walls.0, !walls.1);
    }
    result
}

/// Takes overlay coordinates on `from`'s display to `to`'s, through the physical pixels both lie on: displays can
/// differ in how many pixels make a DIP.
fn mapping(from: &Screen, to: &Screen) -> Mapping {
    let (a, b) = (from.pixels_per_point(), to.pixels_per_point());
    let (here, there) = (&from.monitor.rect, &to.monitor.rect);
    Mapping { scale: a / b, shift: V2::new((here.left - there.left) as f32 / b, (there.bottom - here.bottom) as f32 / b) }
}

/// Moves windows' snow to the display it now lies on, as when a window is dragged across: each display has a
/// simulation of its own, and the snow would otherwise fall off the old one's edge and be lost.
fn hand_over(screens: &mut [Screen], owners: &mut HashMap<isize, String>, tracker: &Tracker, now: i64) {
    for (&id, owner) in &tracker.owners {
        let Some(previous) = owners.get(&id).filter(|previous| *previous != owner) else { continue };
        let (Some(a), Some(b)) =
            (screens.iter().position(|screen| screen.monitor.name == *previous), screens.iter().position(|screen| screen.monitor.name == *owner))
        else {
            continue;
        };
        let Some(snow) = screens[a].simulation.take_window(id) else { continue };
        let mapping = mapping(&screens[a], &screens[b]);
        screens[b].simulation.adopt_window(id, snow, mapping);
        screens[a].rewatch();
        screens[b].rewatch();
        screens[b].wake(now);
        log!("window snow from {previous} to {owner}");
    }
    owners.clone_from(&tracker.owners);
}

/// Gives each display about to draw the snow of windows reaching over it that another display keeps.
fn lend(screens: &mut [Screen], tracker: Option<&Tracker>, due: i64) {
    for index in 0..screens.len() {
        if screens[index].next_due > due {
            continue;
        }
        let borrowed = tracker.map_or_else(Vec::new, |tracker| borrowed(screens, index, tracker));
        screens[index].simulation.set_borrowed(borrowed);
    }
}

/// The snow of windows kept by other displays, where it reaches over display `index`, in its coordinates: a window
/// lying across two displays keeps its drift in one piece instead of ending at the edge.
fn borrowed(screens: &[Screen], index: usize, tracker: &Tracker) -> Vec<Borrowed> {
    let screen = &screens[index];
    let mut borrowed = Vec::new();
    for (&id, owner) in &tracker.owners {
        if *owner == screen.monitor.name {
            continue;
        }
        let Some(home) = screens.iter().find(|other| other.monitor.name == *owner) else { continue };
        borrowed.extend(lent(home, screen, id, tracker));
    }
    borrowed
}

/// The snow `home` keeps for window `id`, in the coordinates of `screen`, when it shows there.
fn lent(home: &Screen, screen: &Screen, id: isize, tracker: &Tracker) -> Option<Borrowed> {
    let r = tracker.rect(id)?;
    if !reaches(&r, screen) {
        return None;
    }
    let lent = home.simulation.lend(id)?.mapped(mapping(home, screen));
    let (width, height) = screen.size();
    let [left, bottom, right, top] = lent.bounds();
    (right > 0.0 && left < width as f32 && top > 0.0 && bottom < height as f32).then_some(lent)
}

/// Whether the drift on a window with these bounds may show on `screen`.
fn reaches(r: &RECT, screen: &Screen) -> bool {
    let here = &screen.monitor.rect;
    // The drift stands above the window's top edge, never as high as this.
    let reach = (300.0 * screen.pixels_per_point()) as i32;
    r.left < here.right && r.right > here.left && r.top - reach < here.bottom && r.top + 20 > here.top
}

/// Whether display `index` keeps the snow of a window that shows on another display, which draws it from there.
fn lends(screens: &[Screen], index: usize, tracker: &Tracker) -> bool {
    let home = &screens[index];
    tracker
        .owners
        .iter()
        .filter(|(_, owner)| **owner == home.monitor.name)
        .any(|(&id, _)| screens.iter().enumerate().any(|(other, screen)| other != index && lent(home, screen, id, tracker).is_some()))
}

/// Passes on the snow that went from one display to another this frame: snow that fell on a window's drift lent by
/// another display goes to that one, and snow thrown past an edge two displays share goes on falling on the other side.
/// A display resting wakes for what it gets.
fn pass_snow(screens: &mut [Screen], tracker: &Tracker, now: i64) {
    for index in 0..screens.len() {
        for caught in screens[index].simulation.take_caught() {
            let Some(home) = tracker.owners.get(&caught.id).and_then(|owner| screens.iter().position(|screen| screen.monitor.name == *owner)) else {
                continue;
            };
            let mapping = mapping(&screens[index], &screens[home]);
            screens[home].simulation.catch(&caught, mapping);
            screens[home].stir(now);
        }
        let strays = screens[index].simulation.take_strays();
        if strays.is_empty() {
            continue;
        }
        let (here, scale) = (screens[index].monitor.rect, screens[index].pixels_per_point());
        let mut passed: Vec<(usize, Vec<Stray>)> = Vec::new();
        for stray in strays {
            let point = stray.position();
            let (x, y) = (here.left as f32 + point.x * scale, here.bottom as f32 - point.y * scale);
            let Some(next) = screens.iter().enumerate().position(|(other, screen)| {
                let r = &screen.monitor.rect;
                other != index && !screen.covered() && x >= r.left as f32 && x < r.right as f32 && y < r.bottom as f32
            }) else {
                continue;
            };
            match passed.iter_mut().find(|(other, _)| *other == next) {
                Some((_, strays)) => strays.push(stray),
                None => passed.push((next, vec![stray])),
            }
        }
        for (next, strays) in passed {
            let mapping = mapping(&screens[index], &screens[next]);
            screens[next].simulation.adopt_strays(strays, mapping);
            screens[next].stir(now);
        }
    }
}

fn find_layer() -> Option<DesktopLayer> {
    let layer = desktop::find();
    log!("desktop layer: {layer:?}");
    layer
}

/// Gives each display the snow in its wallpaper while the wallpaper is read, and lets it go when not; makes it again for
/// one whose window went with Explorer.
fn follow_pictures(gpu: &Gpu, settings: &Settings, screens: &mut [Screen], layer: &mut Option<DesktopLayer>, wallpapers: Option<&Wallpapers>) {
    let wanted = settings.reads_wallpaper();
    let mut lost = false;
    for screen in screens.iter_mut() {
        if screen.picture.as_ref().is_some_and(|picture| !wanted || !picture.alive()) {
            lost |= wanted;
            screen.picture = None;
            screen.simulation.set_picture(None, None);
        }
    }
    if let (true, Some(desktop)) = (wanted && !lost, layer.as_ref()) {
        screens.iter().for_each(|screen| screen.raise_picture(desktop));
    }
    if !wanted || screens.iter().all(|screen| screen.picture.is_some()) {
        return;
    }
    if layer.is_none() || lost {
        *layer = find_layer();
    }
    let Some(desktop) = *layer else { return };
    for screen in screens.iter_mut().filter(|screen| screen.picture.is_none()) {
        match PictureSnow::new(gpu, &screen.monitor, &desktop, screen.overlay_behind()) {
            Ok(picture) => {
                screen.picture = Some(picture);
                if let Some(wallpapers) = wallpapers {
                    screen.update_backdrop(wallpapers, gpu);
                }
            }
            Err(error) => log!("{}: no window for the wallpaper's snow: {error}", screen.monitor.name),
        }
    }
}

fn new_simulation(monitor: &Monitor, settings: &Settings) -> SnowSimulation {
    let (width, height) = dip_size(monitor);
    let mut simulation = SnowSimulation::new(width as f32, height as f32, settings.intensity as f32 / 100.0);
    simulation.thaws = settings.melt;
    simulation.accumulates = settings.accumulates();
    simulation.ground_settles = settings.ground;
    simulation.picture_frost = settings.wallpaper;
    simulation.picture_depth = settings.depth;
    simulation.restore_picture(settings.picture_level as f32 / 1000.0);
    simulation.falling_opacity = settings.opacity as f32 / 100.0;
    simulation.set_wind(blowing(settings));
    simulation.set_snowfall_held(!settings.welcomed);
    simulation.set_halloween(halloween::shows(settings));
    simulation.set_new_year(new_year::shows(settings));
    simulation.set_modes(&settings.picked.modes());
    simulation.preseed();
    simulation
}

/// The wind blowing now: as set, or where it has wandered to.
fn blowing(settings: &Settings) -> V2 {
    if settings.wind_random { wind::wandering_now() } else { settings.wind.vector() }
}

fn power_budget() -> PowerBudget {
    let mut status = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
        return PowerBudget::Full;
    }
    if status.SystemStatusFlag == 1 {
        PowerBudget::Saver
    } else if status.ACLineStatus == 0 {
        PowerBudget::Battery
    } else {
        PowerBudget::Full
    }
}

/// What a frame costs on this thread, written to the log twice a minute.
struct Stats {
    since: i64,
    steps: u32,
    draws: u32,
    busy: i64,
    sprites: usize,
}

impl Stats {
    fn new(now: i64) -> Stats {
        Stats { since: now, steps: 0, draws: 0, busy: 0, sprites: 0 }
    }

    fn frame(&mut self, drew: bool, busy: i64, sprites: usize) {
        self.steps += 1;
        self.draws += drew as u32;
        self.busy += busy;
        self.sprites = self.sprites.max(sprites);
    }

    fn report(&mut self, clock: &Clock, now: i64, tracker: &mut Tracker) {
        let elapsed = clock.seconds(now - self.since);
        if elapsed < 30.0 {
            return;
        }
        let busy = clock.seconds(self.busy);
        let listing = clock.seconds(tracker.cost);
        log!(
            "frames: {:.1} steps/s, {:.1} draws/s, {:.0} µs per step, {:.2}% of a core, up to {} sprites; windows: {:.1} reads/s, {:.0} µs per read",
            self.steps as f64 / elapsed,
            self.draws as f64 / elapsed,
            busy * 1e6 / self.steps.max(1) as f64,
            (busy + listing) / elapsed * 100.0,
            self.sprites,
            tracker.listings as f64 / elapsed,
            listing * 1e6 / tracker.listings.max(1) as f64
        );
        *self = Stats::new(now);
        tracker.listings = 0;
        tracker.cost = 0;
    }
}
