use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Media::Control::{GlobalSystemMediaTransportControlsSessionManager, GlobalSystemMediaTransportControlsSessionPlaybackStatus};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RegNotifyChangeKeyValue, RegOpenKeyExW};

use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MONITORINFOEXW, MonitorFromWindow, ScreenToClient,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::SetEvent;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_MENU};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Error, PCWSTR, Result, w};

use driftdock_ipc::{
    BridgeReader, BridgeSnapshot, DriftDockSettings, MascotKind, PALETTE_SUMMER, PALETTE_WINTER, SeasonPreset, WEATHER_CLEAR, aura_style_index,
    season_palette_index,
};
use crate::seasonal_mascot::{SeasonalMascot,View,planner::Options as SkillOptions};
use snowhush_core::geometry::V2;
use snowhush_core::halloween::moonlit;
use snowhush_core::simulation::{Pace, SnowSimulation, WindowId, WindowSurface};

use crate::desktop::DesktopLayer;
use crate::light::{Backdrop, Sky, Wallpapers};
use crate::log;
use crate::picture::PictureSnow;
use crate::prefs::Settings;
use crate::render::{Ambient, Gpu, LANTERN_REACH, MAX_FOOTPRINTS, Surface};
use crate::santa::{DockZone, MascotTuning, MenuBarZone, Santa, SantaInput};
use crate::tracker::{COVER_ONLY, Tracker, class_name, cloaked, local_frame, process_name};

const CLASS: PCWSTR = w!("SnowhushOverlay");
/// Seconds the snow takes to fade out of a full-screen app's way, and back in once it goes.
const FADE_OUT: f32 = 0.25;
const FADE_IN: f32 = 0.35;

thread_local! {
    /// Set by an overlay window when the displays change under it.
    pub static DISPLAYS_CHANGED: Cell<bool> = const { Cell::new(false) };
    /// Set by an overlay window when the desktop picture or colour changes.
    pub static BACKDROP_CHANGED: Cell<bool> = const { Cell::new(false) };
    /// The windows at the top last logged by `lowest_open_popup`.
    static TOP_LOGGED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// How much the snow may spend on drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerBudget {
    Full,
    /// On battery: frame rates of about 60 at most, at a whole fraction of the display's rate; faster ones are hard
    /// to tell apart in snow anyway.
    Battery,
    /// Energy saver: a little less snow, drawn a little less often.
    Saver,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Monitor {
    pub name: String,
    /// The work area in physical pixels: the taskbar is the ground the snow settles on, so it is left out,
    /// unless the snow goes behind the taskbar, or rain runs down it, which it then reaches down past to the bottom of
    /// the display; the whole display while a full-screen app the snow shows over has put the taskbar away.
    pub rect: RECT,
    /// The whole display in physical pixels.
    pub bounds: RECT,
    pub dpi: u32,
    pub refresh: u32,
}

impl Monitor {
    fn is_primary(&self) -> bool {
        self.bounds.left == 0 && self.bounds.top == 0
    }
}

pub fn monitors(over_taskbar: bool, full_screen: &HashSet<String>) -> Vec<Monitor> {
    unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) };
        list.push(monitor);
        true.into()
    }
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(collect), LPARAM(&raw mut handles as isize));
    }
    handles
        .into_iter()
        .filter_map(|handle| unsafe {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(handle, (&raw mut info).cast::<MONITORINFO>()).as_bool() {
                return None;
            }
            let (mut dpi, mut _y) = (96, 96);
            let _ = GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
            let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            let refresh = if EnumDisplaySettingsW(PCWSTR(info.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode).as_bool() {
                mode.dmDisplayFrequency
            } else {
                60
            };
            let length = info.szDevice.iter().position(|&c| c == 0).unwrap_or(info.szDevice.len());
            let (work, bounds) = (info.monitorInfo.rcWork, info.monitorInfo.rcMonitor);
            let name = String::from_utf16_lossy(&info.szDevice[..length]);
            let rect = if full_screen.contains(&name) {
                bounds
            } else if over_taskbar {
                RECT { bottom: bounds.bottom, ..work }
            } else {
                work
            };
            Some(Monitor { name, rect, bounds: info.monitorInfo.rcMonitor, dpi, refresh })
        })
        .collect()
}

/// Which side edges of a display's work area, left and right, have no display past them, so snow heaps up against them.
pub fn walls(monitor: &Monitor, displays: &[Monitor]) -> (bool, bool) {
    let (area, bounds) = (monitor.rect, monitor.bounds);
    let beside = |edge: fn(&RECT) -> i32, x: i32| {
        displays
            .iter()
            .any(|other| other.bounds != bounds && other.bounds.top < bounds.bottom && other.bounds.bottom > bounds.top && edge(&other.bounds) == x)
    };
    // A taskbar along a side stands between the snow and any display past it.
    (area.left != bounds.left || !beside(|r| r.right, bounds.left), area.right != bounds.right || !beside(|r| r.left, bounds.right))
}

/// The display's vertical blanks on the performance counter: frames are started just after one, so they keep pace with it.
pub struct Clock {
    pub frequency: i64,
    period: i64,
    phase: i64,
    hz: f64,
}

impl Clock {
    pub fn new() -> Clock {
        let mut frequency = 0;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut frequency);
        }
        let mut clock = Clock { frequency, period: frequency / 60, phase: 0, hz: 60.0 };
        clock.refresh();
        clock
    }

    pub fn now() -> i64 {
        let mut now = 0;
        unsafe {
            let _ = QueryPerformanceCounter(&mut now);
        }
        now
    }

    pub fn refresh(&mut self) {
        let mut info = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
        if unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) }.is_err() || info.qpcRefreshPeriod == 0 {
            return;
        }
        self.period = info.qpcRefreshPeriod as i64;
        self.phase = info.qpcVBlank as i64;
        let ratio = info.rateRefresh;
        self.hz = if ratio.uiDenominator > 0 { ratio.uiNumerator as f64 / ratio.uiDenominator as f64 } else { 60.0 };
    }

    /// When to start the frame after one started at `now`, at `rate` frames per second.
    fn schedule(&self, now: i64, rate: u32) -> i64 {
        let divisor = (self.hz / rate as f64).round().max(1.0) as i64;
        let earliest = now + divisor * self.period - self.period / 2;
        let vblanks = (earliest - self.phase + self.period - 1).div_euclid(self.period);
        self.phase + vblanks * self.period + self.frequency / 2000
    }

    pub fn seconds(&self, ticks: i64) -> f64 {
        ticks as f64 / self.frequency as f64
    }

    pub fn tolerance(&self) -> i64 {
        self.period / 4
    }
}

struct Overlay(HWND);

/// A hidden top-level window for the system's broadcasts about displays and the wallpaper,
/// which overlays behind windows, as child windows, never get.
pub struct Listener {
    _window: Overlay,
}

pub fn listen() -> Result<Listener> {
    register_class()?;
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("Snowhush"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?;
        Ok(Listener { _window: Overlay(window) })
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

/// Live seasonal feature flags synced from DriftDock Settings (`settings.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxFeatures {
    pub mascot: MascotKind,
    skills:SkillOptions,
    pub interactive_snowballs: bool,
    pub garland: bool,
    pub aurora: bool,
    pub countdown: bool,
    pub season_palette: u8,
    pub weather_sync: bool,
    pub mascot_tuning: MascotTuning,
}

impl Default for FxFeatures {
    fn default() -> Self {
        Self {
            mascot: MascotKind::Santa,
            skills:SkillOptions::default(),
            interactive_snowballs: true,
            garland: true,
            aurora: true,
            countdown: true,
            season_palette: 0,
            weather_sync: false,
            mascot_tuning: MascotTuning::default(),
        }
    }
}

impl FxFeatures {
    pub fn selected(dd:&DriftDockSettings)->MascotKind{
        dd.mascot_config.resolve(dd.active.mascot,SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
    }
    #[must_use]
    pub fn from_settings(dd: &DriftDockSettings) -> Self {
        let p = &dd.active;
        let mc = &dd.mascot_config;
        let mascot=Self::selected(dd);
        Self {
            mascot,
            skills:SkillOptions::from_settings(dd,mascot),
            interactive_snowballs: p.interactive_snowballs,
            garland: p.garland,
            aurora: p.aurora,
            countdown: p.countdown,
            season_palette: season_palette_index(&p.id, p.particle_mode),
            weather_sync: dd.weather_sync,
            mascot_tuning: MascotTuning {
                scale: (mc.scale.clamp(65, 150) as f32) / 100.0,
                speed: (mc.speed.clamp(50, 160) as f32) / 100.0,
                magic_aura: mc.magic_aura,
                aura_palette: aura_style_index(&mc.aura_style),
                speech_bubbles: mc.speech_bubbles,
                snowball_roll: mc.snowball_roll,
                sleigh_flights: mc.sleigh_flights,
            },
        }
    }

    #[must_use]
    pub fn from_preset(p: &SeasonPreset, weather_sync: bool) -> Self {
        Self {
            mascot: p.mascot,
            skills:SkillOptions::default(),
            interactive_snowballs: p.interactive_snowballs,
            garland: p.garland,
            aurora: p.aurora,
            countdown: p.countdown,
            season_palette: season_palette_index(&p.id, p.particle_mode),
            weather_sync,
            mascot_tuning: MascotTuning::default(),
        }
    }
}

impl From<&SeasonPreset> for FxFeatures {
    fn from(p: &SeasonPreset) -> Self {
        Self::from_preset(p, false)
    }
}

/// The snow on one display: its overlay window, drawing surface and simulation.
pub struct Screen {
    pub monitor: Monitor,
    pub simulation: SnowSimulation,
    pub next_due: i64,
    surface: Surface,
    overlay: Overlay,
    size: (u32, u32),
    last_step: i64,
    idle_frames: u32,
    interactive_rate: u32,
    /// Every frame at `interactive_rate`, whatever the snow is doing and whatever the power.
    pub max_rate: bool,
    surfaces: Vec<WindowSurface>,
    /// The taskbar's ledge while it rains, as last seen: one that hides itself slides in and out with no window
    /// changing, so it is looked at every frame.
    taskbar: Option<WindowSurface>,
    /// This display's taskbar as last found, and when it was last looked for: finding it goes through every
    /// top-level window, too slow to do every frame.
    taskbar_window: Cell<(Option<HWND>, Option<Instant>)>,
    /// Muelle's dock ledge on this display (locked to its resting frame during hover magnification).
    muelle_dock: Option<WindowSurface>,
    muelle_window: Cell<(Option<HWND>, Option<Instant>)>,
    muelle_menubar: Cell<(Option<HWND>, Option<Instant>)>,
    /// Settled resting (left, right, height) in physical pixels, saved only after 250 ms stability.
    muelle_dock_rest: Cell<Option<(i32, i32, i32)>>,
    muelle_dock_seen: Cell<Option<(i32, Instant)>>,
    muelle_dock_expanded: Cell<bool>,
    dock_hover_x: f32,
    dock_hover_amount: f32,
    santa: Option<Santa>,
    seasonal_mascot: SeasonalMascot,
    preview_seen:u64,
    demo:crate::seasonal_mascot::demo::Demo,
    santa_footprints: Vec<[f32; 4]>,
    prev_left_down: bool,
    pub fx_features: FxFeatures,
    pub redraw_fx: bool,
    bridge: Option<BridgeReader>,
    bridge_retry_at: Option<Instant>,
    is_primary: bool,
    /// Whether the simulation has had this overlay's windows at least once: one made anew for a change of settings
    /// carries on a simulation with the old overlay's, which might be gone, as the taskbar's are behind it.
    synced: bool,
    windows_seen: u64,
    windows_changed_at: i64,
    covered: bool,
    /// How much of the snow shows, from 0 to 1.
    opacity: f32,
    backdrop: Option<Backdrop>,
    shadow_tint: [f32; 4],
    layer: Option<DesktopLayer>,
    behind_taskbar: bool,
    /// Where the cursor's candlelight was last drawn.
    lantern_at: V2,
    /// The snow lying in the display's wallpaper, while it is read for that or for its depth.
    pub picture: Option<PictureSnow>,
}

impl Screen {
    /// `layer` puts the snow behind windows, in the desktop's wallpaper layer; without it the snow is on top of everything.
    /// On failure the simulation comes back, so its snow can go elsewhere.
    pub fn new(
        gpu: &Gpu,
        monitor: Monitor,
        simulation: SnowSimulation,
        settings: &Settings,
        layer: Option<DesktopLayer>,
    ) -> std::result::Result<Screen, (Error, SnowSimulation)> {
        let size = dip_size(&monitor);
        let (overlay, surface) = match Self::overlay(gpu, &monitor, size, settings.show_in_screenshots, layer) {
            Ok(parts) => parts,
            Err(error) => return Err((error, simulation)),
        };
        let is_primary = monitor.is_primary();
        Ok(Screen {
            interactive_rate: monitor.refresh.clamp(60, 120),
            max_rate: settings.max_performance,
            monitor,
            simulation,
            next_due: 0,
            surface,
            overlay,
            size,
            last_step: 0,
            idle_frames: 0,
            surfaces: Vec::new(),
            taskbar: None,
            taskbar_window: Cell::new((None, None)),
            muelle_dock: None,
            muelle_window: Cell::new((None, None)),
            muelle_menubar: Cell::new((None, None)),
            muelle_dock_rest: Cell::new(None),
            muelle_dock_seen: Cell::new(None),
            muelle_dock_expanded: Cell::new(false),
            dock_hover_x: 0.0,
            dock_hover_amount: 0.0,
            santa: (is_primary && layer.is_none()).then(|| {
                let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1337, |d| d.as_nanos() as u64);
                Santa::new(seed)
            }),
            seasonal_mascot: SeasonalMascot::new(SystemTime::now().duration_since(UNIX_EPOCH).map_or(777, |d| d.as_nanos() as u64)),
            santa_footprints: Vec::new(),
            prev_left_down: false,
            fx_features: FxFeatures::default(),
            demo:crate::seasonal_mascot::demo::Demo::new(),
            preview_seen:SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64,
            redraw_fx: true,
            bridge: is_primary.then(BridgeReader::open).flatten(),
            bridge_retry_at: None,
            is_primary,
            synced: false,
            windows_seen: 0,
            windows_changed_at: 0,
            covered: false,
            opacity: 1.0,
            backdrop: None,
            shadow_tint: [0.0; 4],
            layer,
            behind_taskbar: settings.behind_taskbar,
            lantern_at: V2::new(-10_000.0, -10_000.0),
            picture: None,
        })
    }

    fn overlay(
        gpu: &Gpu,
        monitor: &Monitor,
        size: (u32, u32),
        shown_in_screenshots: bool,
        layer: Option<DesktopLayer>,
    ) -> Result<(Overlay, Surface)> {
        let overlay = Overlay(match layer {
            Some(layer) => create_behind(&monitor.rect, &layer)?,
            None => create_overlay(&monitor.rect, shown_in_screenshots)?,
        });
        let (physical_width, physical_height) = physical_size(monitor);
        let scale = (physical_width as f32 / size.0 as f32, physical_height as f32 / size.1 as f32);
        let surface = Surface::new(gpu, overlay.0, size.0, size.1, scale)?;
        Ok((overlay, surface))
    }

    /// Steps the snow and draws it if anything visible changed; returns whether it drew.
    /// `windows` is left out while snow on windows is off.
    pub fn frame(&mut self, gpu: &Gpu, clock: &Clock, now: i64, budget: PowerBudget, sky: Sky, time: f32, windows: Option<&Tracker>) -> Result<bool> {
        let dt = if self.last_step == 0 { 1.0 / 60.0 } else { clock.seconds(now - self.last_step).min(0.05) as f32 };
        self.last_step = now;
        let mut bridge_snap = self.poll_bridge();
        if self.is_primary && self.layer.is_none() && crate::smoke_seconds().is_some(){
            static FIXTURE:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
            if let Some(side)=FIXTURE.get_or_init(||std::env::args().find_map(|s|s.strip_prefix("--test-dock=").map(str::to_owned))){
                let r=self.monitor.rect;
                let x=(r.left+r.right)/2;
                let rect=match side.as_str(){
                    "left"=>[r.left+8,r.top+120,r.left+88,r.bottom-120],
                    "right"=>[r.right-88,r.top+120,r.right-8,r.bottom-120],
                    _=>[x-380,r.bottom-95,x+380,r.bottom-12],
                };
                bridge_snap=Some(BridgeSnapshot{dock_visible:1,dock_rect:rect,..Default::default()});
            }
        }
        if let Some(tracker) = windows {
            self.follow(tracker, clock, now, bridge_snap);
        }
        let cursor = self.cursor();
        let mut changed = self.simulation.step(dt, cursor) || self.redraw_fx;
        let mut dock_animating = false;
        let mut santa_lively = false;
        let mut aura_draw = None;
        let mut santa_draw = None;
        let mut snowball_draw = None;
        let mut seasonal_draw = None;
        let mut scene_draw = None;
        let mut buddy_draw = None;
        let mut prop_draw = None;
        let mut sleigh_draw = None;
        let mut speech_draw = None;
        let prev_fp_len = self.santa_footprints.len();
        for fp in &mut self.santa_footprints {
            fp[1] += dt;
            if fp[1] >= 14.0 {
                changed = true;
            }
        }
        self.santa_footprints.retain(|fp| fp[1] < 24.0);
        if self.santa_footprints.len() != prev_fp_len {
            changed = true;
        }
        let dock_max_lift = bridge_snap
            .filter(|b| b.dock_visible != 0)
            .map(|b| b.hover_max_lift)
            .unwrap_or_else(|| self.muelle_dock.as_ref().map_or(28.0, |d| (d.frame.height * 0.40).clamp(18.0, 28.0)));
        let ipc_hover = bridge_snap.filter(|b| b.dock_visible != 0);
        let dock_hovering = if let Some(snap) = ipc_hover {
            snap.hover_amount > 0.001
        } else if let Some(dock) = &self.muelle_dock {
            let top = dock.frame.y + dock.frame.height;
            let expanded = self.muelle_dock_expanded.get();
            let in_x = cursor.x >= dock.frame.x - 44.0 && cursor.x <= dock.frame.x + dock.frame.width + 44.0;
            let max_y = if expanded { top + 56.0 } else { top + 10.0 };
            in_x && cursor.y >= (dock.frame.y - 10.0).max(-10.0) && cursor.y <= max_y
        } else {
            false
        };
        let prev_amount = self.dock_hover_amount;
        let prev_x = self.dock_hover_x;
        if let Some(snap) = ipc_hover {
            let local_pt = self.local(snap.hover_x, self.monitor.bounds.bottom as f32);
            self.dock_hover_x = local_pt.x;
            self.dock_hover_amount = snap.hover_amount.clamp(0.0, 1.0);
        } else if self.muelle_dock.is_none() {
            self.dock_hover_amount = 0.0;
        } else {
            let target_amount = if dock_hovering { 1.0 } else { 0.0 };
            let lift_speed = if dock_hovering { 16.0 } else { 10.0 };
            self.dock_hover_amount += (target_amount - self.dock_hover_amount) * (1.0 - (-dt * lift_speed).exp());
            if !dock_hovering && self.dock_hover_amount < 0.002 {
                self.dock_hover_amount = 0.0;
            } else if dock_hovering && self.dock_hover_amount > 0.998 {
                self.dock_hover_amount = 1.0;
            }
            if dock_hovering {
                if prev_amount < 0.05 {
                    self.dock_hover_x = cursor.x;
                } else {
                    self.dock_hover_x += (cursor.x - self.dock_hover_x) * (1.0 - (-dt * 28.0).exp());
                }
            }
        }
        if (self.dock_hover_amount - prev_amount).abs() > 0.0005
            || (self.dock_hover_amount > 0.002 && (self.dock_hover_x - prev_x).abs() > 0.1)
        {
            changed = true;
            dock_animating = true;
        }
        let radius = ipc_hover.map(|b| b.hover_radius_dip).filter(|r| *r > 0).unwrap_or(175);
        let dock_hover = [self.dock_hover_x, self.dock_hover_amount, dock_max_lift, f32::from(radius)];
        let dock_zone = self
            .ipc_dock_zone(bridge_snap)
            .or_else(|| self.muelle_dock.as_ref().map(|d| DockZone { left: d.frame.x, right: d.frame.x + d.frame.width, top: d.frame.y + d.frame.height }))
            .or_else(|| self.fallback_taskbar_zone());
        let menubar_zone = self.ipc_menubar_zone(bridge_snap).or_else(|| self.muelle_menubar_zone());
        let mut santa_ground_x = None;
        let mut santa_splash = None;
        let mut santa_scoop: Option<(f32, f32)> = None;
        let mut pending_meta: Vec<f32> = Vec::new();
        let mut pending_steps: Vec<(f32, f32)> = Vec::new();
        let local_time = unsafe { GetLocalTime() };
        let local_hour = local_time.wHour as u32;
        let mascot_active = self.fx_features.mascot != MascotKind::None;
        let santa_input = if self.santa.is_some()
            && mascot_active
            && (self.fx_features.interactive_snowballs || self.fx_features.mascot != MascotKind::Santa)
        {
            self.poll_santa_input(cursor, dock_zone)
        } else {
            SantaInput::default()
        };
        let santa_burst = santa_input.left_clicked || santa_input.throw_snowball;
        let opt=self.fx_features.skills;
        let preview=opt.preview.and_then(|(stamp,i)|{
            let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
            if stamp>self.preview_seen && stamp.abs_diff(now)<6000 && opt.allows(i){
                self.preview_seen=stamp;Some(i)
            }else{None}
        });
        let (demo,capture)=if self.is_primary && !self.covered{self.demo.tick(self.fx_features.mascot)}else{(None,None)};
        self.surface.capture=capture;
        let preview=demo.or(preview);
        if matches!(self.fx_features.mascot,MascotKind::Santa|MascotKind::None){self.seasonal_mascot.cancel();}
        if self.fx_features.mascot == MascotKind::Santa
            && let Some(santa) = &mut self.santa
        {
            let mut tuning=self.fx_features.mascot_tuning;
            tuning.snowball_roll&=opt.allows(13);
            tuning.sleigh_flights&=opt.disabled!=u32::MAX;
            santa.set_tuning(tuning);
            santa.configure_moves(opt.disabled,preview,self.simulation.width(),self.simulation.height());
            let music_playing = MUSIC_PLAYING.load(Ordering::Relaxed);
            if local_time.wMonth == 1 && local_time.wDay == 1 && local_hour == 0 && local_time.wMinute < 5 {
                santa.trigger_new_year_barrage();
            }
            let out = santa.step_with_input(
                dt,
                self.simulation.width(),
                self.simulation.height(),
                dock_zone,
                menubar_zone,
                dock_hover,
                Some((cursor.x, cursor.y)),
                local_hour,
                music_playing,
                santa_input,
            );
            aura_draw = out.aura;
            santa_draw = out.santa;
            snowball_draw = out.snowball;
            scene_draw = out.scene;
            buddy_draw = out.buddy;
            prop_draw = out.prop;
            sleigh_draw = out.sleigh;
            speech_draw = out.speech;
            santa_lively = out.events.lively;
            changed |= out.events.dirty;
            santa_ground_x = out.events.ground_x;
            santa_splash = out.events.splash;
            santa_scoop = out.events.scoop;
            if let Some((tx, ty, force)) = out.events.trail {
                self.simulation.emit_magic_trail(tx, ty, force);
                changed = true;
            }
            if let Some((bx, by, vx, vy)) = out.events.snowball {
                self.simulation.emit_santa_snowball(bx, by, vx, vy);
                changed = true;
            }
            if let Some((px, py, pr)) = out.events.snowball_pop {
                self.simulation.emit_snowball_pop(px, py, pr);
                changed = true;
            }
            if let Some((fx, fy)) = out.events.firework {
                self.simulation.emit_santa_firework(fx, fy);
                changed = true;
            }
            if let Some((sx, sy)) = out.events.sparkler {
                self.simulation.emit_santa_sparkler(sx, sy, dt);
                changed = true;
            }
            for &(sx, meta) in out.events.steps() {
                pending_steps.push((sx, 0.0));
                pending_meta.push(meta);
            }
        } else if self.santa.is_some()
            && !matches!(self.fx_features.mascot, MascotKind::Santa | MascotKind::None)
        {
            let size=[self.simulation.width(),self.simulation.height()];
            let frame=bridge_snap.and_then(|b|self.ipc_dock_frame(b)).or_else(||self.muelle_dock.as_ref().map(|d|d.frame));
            let (side,zone)=if let Some(f)=frame.filter(|f| f.height>f.width*1.6){
                let left=f.x<size[0]*0.5;
                (if left{-1}else{1},Some(DockZone{left:f.y,right:f.y+f.height,top:if left{f.x+f.width+26.}else{size[0]-f.x+26.}}))
            }else{(0,dock_zone)};
            let hidden=self.covered||bridge_snap.is_some_and(|b| b.dock_visible==0 && b.dock_rect!=[0;4]);
            if demo.is_some(){log!("skill ground hidden={hidden}, side={side}, dock={}, zone={}",frame.is_some(),zone.is_some());}
            let (x,sample)=self.seasonal_mascot.target_origin();
            let particle=zone.filter(|_|side==0&&(sample||preview.is_some())).and_then(|d|{
                use snowhush_core::simulation::Mode;
                let mode=match self.fx_features.mascot{
                    MascotKind::Fox=>Some(Mode::Autumn),
                    MascotKind::Cat=>Some(Mode::Blossom),
                    _=>None,
                };
                self.simulation.mascot_target(V2{x,y:d.top},mode).map(|p|(p.x,p.y))
            });
            self.seasonal_mascot.options=opt;
            self.seasonal_mascot.force=preview;
            let m=self.monitor.rect;
            let mut active=RECT::default();
            let edge=if matches!(self.fx_features.mascot,MascotKind::Chameleon|MascotKind::Bee) && unsafe{GetWindowRect(GetForegroundWindow(),&mut active)}.is_ok(){
                let a=(active.left-m.left)as f32*size[0]/(m.right-m.left)as f32;
                let b=(active.right-m.left)as f32*size[0]/(m.right-m.left)as f32;
                if (a-x).abs()<(b-x).abs(){a}else{b}
            }else{0.};
            self.seasonal_mascot.view=View{monitor:[m.left,m.top,m.right,m.bottom],window_edge:edge,size,side,hour:local_hour,rain:self.simulation.raining(),dock:frame.is_some(),particle,ceiling:menubar_zone.map_or(size[1],|b|b.bottom_y)};
            self.seasonal_mascot.set_tuning(self.fx_features.mascot_tuning);
            let music_playing = MUSIC_PLAYING.load(Ordering::Relaxed);
            let out = self.seasonal_mascot.step(
                self.fx_features.mascot,
                dt,
                if hidden{None}else{zone},
                if side==0{dock_hover}else{[cursor.y,dock_hover[1],dock_hover[2],dock_hover[3]]},
                Some((cursor.x, cursor.y)),
                music_playing,
                santa_input,
            );
            aura_draw = out.aura;
            if out.draw.is_some()||out.layers.items[0].is_some(){seasonal_draw=Some((self.fx_features.mascot,out.layers));}
            santa_lively = out.lively;
            changed |= out.dirty;
            if let Some((fx, fy)) = out.firework {
                self.simulation.emit_santa_firework(fx, fy);
                changed = true;
            }
        }
        if self.muelle_dock.is_some() {
            if dock_hovering {
                self.santa_footprints.retain(|fp| (fp[0] - cursor.x).abs() >= 44.0);
            }
            changed |= self.simulation.maintain_dock_snow(
                MUELLE_DOCK,
                dt,
                dock_hovering.then_some(cursor.x),
                42.0,
                santa_ground_x,
                &self.santa_footprints,
                &mut pending_steps,
                santa_splash,
            );
            if let Some((sx, sr)) = santa_scoop {
                if self.simulation.scoop_dock_snow(MUELLE_DOCK, sx, sr) > 0.01 {
                    self.santa_footprints.retain(|fp| (fp[0] - sx).abs() >= sr);
                    changed = true;
                }
            }
            for ((step_x, strength), meta) in pending_steps.into_iter().zip(pending_meta) {
                if strength > 0.12 {
                    if self.santa_footprints.len() >= MAX_FOOTPRINTS {
                        self.santa_footprints.remove(0);
                    }
                    self.santa_footprints.push([step_x, 0.0, meta, strength]);
                    changed = true;
                }
            }
        }
        // Ambient lights also animate when precipitation and mascots are disabled.
        changed |= self.is_primary && (self.fx_features.garland || self.fx_features.aurora || self.fx_features.countdown);
        if !changed && self.simulation.is_empty() {
            self.fade(gpu, dt, true);
            self.last_step = 0;
            self.next_due = now + clock.frequency;
            return Ok(false);
        }
        // The lantern follows the cursor even over snow that lies still, on the display it lights.
        let lantern_moved = sky.night > 0.0 && (cursor - self.lantern_at).length() > 0.5 && (self.lit_by(cursor) || self.lit_by(self.lantern_at));
        self.lantern_at = cursor;
        let fading = self.fade(gpu, dt, false);
        if self.hidden() {
            return Ok(false);
        }

        let fastest = if budget == PowerBudget::Full { self.interactive_rate } else { self.interactive_rate.min(60) };
        // 24 only where it divides the display's rate evenly; elsewhere it would judder.
        let calm = if budget == PowerBudget::Saver && self.interactive_rate % 24 == 0 { 24 } else { 30 };
        let rate = match self.simulation.pace() {
            Pace::Calm => calm,
            Pace::Lively => fastest.min(60),
            Pace::Interactive => fastest,
        };
        let rate = if self.max_rate || dock_animating || santa_burst {
            self.interactive_rate
        } else if lantern_moved || fading || santa_lively {
            rate.max(fastest.min(60))
        } else {
            rate
        };
        self.next_due = clock.schedule(now, rate);
        self.idle_frames = if changed || lantern_moved { 0 } else { self.idle_frames + 1 };
        // A still pile only needs a slow refresh for its glints.
        if !(changed
            || lantern_moved
            || fading
            || ((self.simulation.has_snow() || !self.simulation.pumpkins().is_empty()) && self.idle_frames % 2 == 0))
        {
            return Ok(false);
        }
        // Halloween night: cold moonlight, violet shadows and a candle's glow along the drifts' edges.
        let (light, shadow_tint) = moonlit(sky.daylight, self.shadow_tint, sky.night);
        let ambient = Ambient { light, shadow_tint, rim: [1.0, 0.56, 0.2, 0.3 * sky.night], lantern: (cursor, sky.night) };
        let dock_rect = self.muelle_dock.as_ref().map(|d| [d.frame.x, d.frame.y, d.frame.width, d.frame.height]);
        let garland_y = if self.fx_features.garland {
            menubar_zone.map(|b| b.bottom_y).or_else(|| self.is_primary.then_some(self.simulation.height() - 4.0))
        } else {
            None
        };
        let season_palette = self.fx_features.season_palette;
        let weather_clear_night = self.fx_features.weather_sync
            && bridge_snap.is_some_and(|b| b.weather_condition == WEATHER_CLEAR && b.weather_is_night != 0);
        // Nighttime Aurora (22:00..06:00 or clear night via Weather Sync) or Summer evening fireflies (20:00..05:00)
        let aurora_alpha = if season_palette == PALETTE_SUMMER && self.fx_features.aurora && (local_hour >= 20 || local_hour < 5) {
            0.18
        } else if (self.fx_features.aurora || weather_clear_night)
            && garland_y.is_some()
            && (local_hour >= 22 || local_hour < 6 || weather_clear_night)
        {
            0.13
        } else {
            0.0
        };
        let (cd_buf, cd_len) = if self.fx_features.countdown {
            crate::santa::format_ny_countdown(
                local_time.wYear as u32,
                local_time.wMonth as u32,
                local_time.wDay as u32,
                local_hour,
                local_time.wMinute as u32,
                local_time.wSecond as u32,
            )
        } else {
            ([-1; 12], 0)
        };
        let countdown = if self.fx_features.countdown && season_palette == PALETTE_WINTER && self.santa.is_some() && cd_len > 0 {
            menubar_zone
                .map(|b| (&cd_buf[..cd_len], b.bottom_y))
                .or_else(|| self.is_primary.then_some((&cd_buf[..cd_len], self.simulation.height() - 6.0)))
        } else {
            None
        };
        self.surface.draw(
            gpu,
            &self.simulation,
            ambient,
            time,
            dock_rect,
            dock_hover,
            &self.santa_footprints,
            garland_y,
            aurora_alpha,
            season_palette,
            countdown,
            aura_draw,
            santa_draw,
            snowball_draw,
            seasonal_draw,
            scene_draw,
            buddy_draw,
            prop_draw,
            sleigh_draw,
            speech_draw,
        )?;
        self.redraw_fx = false;
        Ok(true)
    }

    /// Whether a candle at this point, in overlay coordinates, lights anything on this display.
    fn lit_by(&self, at: V2) -> bool {
        let reach = LANTERN_REACH * 3.0;
        at.x > -reach && at.y > -reach && at.x < self.simulation.width() + reach && at.y < self.simulation.height() + reach
    }

    /// Hands the simulation the windows on this display when they changed.
    fn follow(&mut self, tracker: &Tracker, clock: &Clock, now: i64, bridge: Option<BridgeSnapshot>) {
        let taskbar = self.taskbar_surface();
        let dock = match bridge {
            Some(s) if self.layer.is_none() && s.hover_radius_dip != 0 => self.ipc_dock_frame(s).map(|frame| WindowSurface {
                id: MUELLE_DOCK, frame, blockers: Vec::new(), cover: Vec::new(), corner_radius: 20.0, corner_exponent: 2.6,
            }),
            _ => self.muelle_dock_surface(),
        };
        let changed = tracker.generation != self.windows_seen || taskbar != self.taskbar || dock != self.muelle_dock;
        if !changed && !tracker.animating() {
            return;
        }
        let since = clock.seconds(now - self.windows_changed_at) as f32;
        // A window that moves outside a drag, as when it is maximized or snapped, jumps there in one go:
        // its snow is left behind instead of being carried along.
        let interval = if tracker.moving() || tracker.animating() || since < 0.1 { since.clamp(1.0 / 120.0, 0.25) } else { 1.0 / 60.0 };
        if changed {
            self.windows_seen = tracker.generation;
            self.taskbar = taskbar;
            self.muelle_dock = dock;
            self.simulation.covers = tracker.covers(&self.monitor.rect, self.size);
            self.simulation.forget_closed(|id| id == MUELLE_DOCK || id == TASKBAR || tracker.exists(id));
            let mut surfaces = tracker.surfaces(&self.monitor.name, &self.monitor.rect, self.size);
            surfaces.extend(self.taskbar.clone());
            surfaces.extend(self.muelle_dock.clone());
            if !(self.synced && surfaces == self.surfaces) {
                self.synced = true;
                // Snow waits for a window gone to another desktop, or maximized or full screen and so without room for it.
                let elsewhere: HashSet<WindowId> = self
                    .surfaces
                    .iter()
                    .map(|surface| surface.id)
                    .filter(|&id| {
                        !surfaces.iter().any(|surface| surface.id == id)
                            && (id == MUELLE_DOCK || tracker.elsewhere(id) || tracker.fills(id, &self.monitor.rect))
                    })
                    .collect();
                self.simulation.update_windows(&surfaces, interval, &HashSet::new(), &elsewhere, false);
                self.surfaces = surfaces;
                self.windows_changed_at = now;
            }
        }
        // A toast sliding in only sweeps the snow: the windows' ledges aren't rewritten every frame for it.
        if tracker.animating() {
            self.simulation.sweep_toasts(&tracker.toast_sweeps(&self.monitor.rect, self.size), interval);
            self.windows_changed_at = now;
        }
    }

    /// While it rains over a taskbar along the bottom of the display, the taskbar is a ledge, as the Dock is on the Mac:
    /// rain bursts on its top edge and runs down over its icons.
    fn taskbar_surface(&self) -> Option<WindowSurface> {
        let bounds = &self.monitor.bounds;
        if self.behind_taskbar || !self.simulation.raining() || self.monitor.rect.bottom != bounds.bottom {
            return None;
        }
        let mut rect = RECT::default();
        unsafe { GetWindowRect(self.taskbar_window()?, &mut rect) }.ok()?;
        // Only one along the bottom, and only while it shows: a hidden one leaves a sliver on the screen.
        let showing = rect.bottom.min(bounds.bottom) - rect.top.max(bounds.top);
        if rect.bottom < bounds.bottom || rect.right - rect.left < (bounds.right - bounds.left) / 2 || showing < 16 {
            return None;
        }
        Some(WindowSurface {
            id: TASKBAR,
            frame: local_frame(&rect, &self.monitor.rect, self.size)?,
            blockers: Vec::new(),
            cover: Vec::new(),
            corner_radius: 0.0,
            corner_exponent: 2.0,
        })
    }

    /// Muelle's dock on this display as a stable snow ledge slightly overlapping the tops of the icons.
    fn muelle_dock_surface(&self) -> Option<WindowSurface> {
        if self.layer.is_some() {
            return None;
        }
        let bounds = &self.monitor.bounds;
        let hwnd = self.muelle_dock_hwnd()?;
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() || cloaked(hwnd) {
            return None;
        }
        let mut rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        let showing = rect.bottom.min(bounds.bottom) - rect.top.max(bounds.top);
        let scale = self.monitor.dpi.max(96) as f32 / 96.0;
        let now = Instant::now();
        let stable_ms = match self.muelle_dock_seen.get() {
            Some((prev_h, since)) if (showing - prev_h).abs() <= 1 => since.elapsed().as_millis() as u64,
            _ => {
                self.muelle_dock_seen.set(Some((showing, now)));
                0
            }
        };
        let mut rest = self.muelle_dock_rest.get();
        let Some((left, right, draw_h, expanded)) = resolve_dock_span(rect.left, rect.right, showing, bounds.left, bounds.right, scale, stable_ms, &mut rest)
        else {
            self.muelle_dock_expanded.set(false);
            return None;
        };
        self.muelle_dock_rest.set(rest);
        self.muelle_dock_expanded.set(expanded);
        if expanded && let Some(prev) = &self.muelle_dock {
            return Some(prev.clone());
        }
        rect.left = left;
        rect.right = right;
        rect.bottom = rect.bottom.min(bounds.bottom);
        // Glass pill top rim sits ~5-6 px below MuelleWindow.top (measured: 1369-1370 vs 1364 at 100% DPI).
        rect.top = rect.bottom - draw_h + (6.0 * scale) as i32;
        if rect.bottom - rect.top < 16 {
            return None;
        }
        let frame = local_frame(&rect, &self.monitor.rect, self.size)?;
        if let Some(prev) = &self.muelle_dock {
            let top_diff = ((frame.y + frame.height) - (prev.frame.y + prev.frame.height)).abs();
            let left_diff = (frame.x - prev.frame.x).abs();
            let right_diff = ((frame.x + frame.width) - (prev.frame.x + prev.frame.width)).abs();
            if top_diff <= 2.0 && left_diff <= 6.0 && right_diff <= 6.0 {
                return Some(prev.clone());
            }
        }
        Some(WindowSurface {
            id: MUELLE_DOCK,
            frame,
            blockers: Vec::new(),
            cover: Vec::new(),
            corner_radius: 20.0,
            corner_exponent: 2.6,
        })
    }

    fn muelle_dock_hwnd(&self) -> Option<HWND> {
        let bounds = &self.monitor.bounds;
        match self.muelle_window.get() {
            (Some(window), _) if unsafe { IsWindow(Some(window)) }.as_bool() && on_display(window, bounds) => return Some(window),
            (None, Some(looked)) if looked.elapsed() < Duration::from_millis(500) => return None,
            _ => {}
        }
        let window = muelle_dock_window(bounds);
        self.muelle_window.set((window, Some(Instant::now())));
        window
    }

    fn muelle_menubar_hwnd(&self) -> Option<HWND> {
        let bounds = &self.monitor.bounds;
        match self.muelle_menubar.get() {
            (Some(window), _) if unsafe { IsWindow(Some(window)) }.as_bool() && on_display(window, bounds) => return Some(window),
            (None, Some(looked)) if looked.elapsed() < Duration::from_millis(500) => return None,
            _ => {}
        }
        let window = muelle_menubar_window(bounds);
        self.muelle_menubar.set((window, Some(Instant::now())));
        window
    }

    /// Empty middle stretch of Muelle's top menu bar on this display where mini-Santa can chill & dance.
    fn muelle_menubar_zone(&self) -> Option<MenuBarZone> {
        if self.layer.is_some() {
            return None;
        }
        let hwnd = self.muelle_menubar_hwnd()?;
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() || cloaked(hwnd) {
            return None;
        }
        let mut rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        let bounds = &self.monitor.bounds;
        let showing = rect.bottom.min(bounds.bottom) - rect.top.max(bounds.top);
        if showing < 16 {
            return None;
        }
        let frame = local_frame(&rect, &self.monitor.rect, self.size)?;
        let w = self.simulation.width();
        // Keep cleanly clear of left CPU/Net widgets (~0..23%) and center music notch / right AI & tray (~44%..100%).
        let left = (w * 0.235).max(frame.x + 120.0);
        let right = (w * 0.435).min(frame.x + frame.width - 120.0);
        if right - left < 80.0 {
            return None;
        }
        Some(MenuBarZone { left, right, bottom_y: frame.y, height: frame.height })
    }

    pub fn drop_window_snow(&mut self) {
        self.muelle_dock = None;
        self.muelle_dock_expanded.set(false);
        self.dock_hover_amount = 0.0;
        self.santa_footprints.clear();
        self.simulation.update_windows(&[], 0.1, &HashSet::new(), &HashSet::new(), false);
        self.simulation.covers.clear();
        self.surfaces.clear();
        self.windows_seen = 0;
    }

    /// Clears settled dock snow and Santa boot footprints (called immediately when switching away from Snow).
    pub fn clear_dock_snow(&mut self) {
        self.santa_footprints.clear();
        self.simulation.clear_dock_snow(MUELLE_DOCK);
    }

    /// Fades the snow out while a full-screen app covers the display, still falling, then hides and stops it, as over
    /// a full-screen app on a Mac; once the app goes, the snow fades back in from where it stopped.
    pub fn set_covered(&mut self, gpu: &Gpu, covered: bool) {
        if covered == self.covered {
            return;
        }
        self.covered = covered;
        if covered{self.seasonal_mascot.cancel();}
        if !covered && self.opacity <= 0.0 {
            let _ = self.surface.set_opacity(gpu, 0.0);
            unsafe {
                let _ = ShowWindow(self.overlay.0, SW_SHOWNOACTIVATE);
            }
        }
        self.resume();
    }

    pub fn suspend(&mut self, gpu: &Gpu) {
        self.set_covered(gpu, true);
        self.fade(gpu, 0.0, true);
    }

    pub fn covered(&self) -> bool {
        self.covered
    }

    /// Faded all the way out under a full-screen app: nothing to draw until it goes.
    pub fn hidden(&self) -> bool {
        self.covered && self.opacity <= 0.0
    }

    /// Takes the fade a step toward shown, or gone under a full-screen app; true while it lasts.
    fn fade(&mut self, gpu: &Gpu, dt: f32, at_once: bool) -> bool {
        let target = if self.covered { 0.0 } else { 1.0 };
        if self.opacity == target {
            return false;
        }
        let step = if at_once { 1.0 } else { dt / if self.covered { FADE_OUT } else { FADE_IN } };
        self.opacity = if target > self.opacity { (self.opacity + step).min(1.0) } else { (self.opacity - step).max(0.0) };
        let _ = self.surface.set_opacity(gpu, self.opacity);
        if self.hidden() {
            unsafe {
                let _ = ShowWindow(self.overlay.0, SW_HIDE);
            }
        }
        true
    }

    /// Picks up the shadow colour again if the desktop picture changed, and the picture's snow its wallpaper.
    pub fn update_backdrop(&mut self, wallpapers: &Wallpapers, gpu: &Gpu) {
        if let Some(picture) = &mut self.picture {
            picture.show(wallpapers.wallpaper(&self.monitor.bounds), gpu, &mut self.simulation);
        }
        let backdrop = wallpapers.backdrop(&self.monitor.bounds);
        if backdrop == self.backdrop {
            return;
        }
        self.shadow_tint = backdrop.as_ref().and_then(|backdrop| wallpapers.tint(backdrop)).unwrap_or([0.0; 4]);
        let unreachable = if matches!(backdrop, Some(Backdrop::Picture(_, None))) { "; its picture can't be opened" } else { "" };
        let described = backdrop.as_ref().map(|backdrop| wallpapers.described(backdrop)).unwrap_or_default();
        log!("backdrop of {}: {backdrop:?}, shadow {:?}{unreachable}; {described}", self.monitor.name, self.shadow_tint);
        self.backdrop = backdrop;
    }

    /// Looks after the snow in the wallpaper's picture, `now` in seconds: `frost` draws it, and `fighting` has snowmen
    /// walk it.
    pub fn tick_picture(&mut self, gpu: &Gpu, frost: bool, fighting: bool, room: &mut snowhush_core::snowman::room::Room, hint: &str, now: f64) {
        let area = dip_rect(&self.monitor, &self.monitor.rect);
        let covered = self.covered;
        // The friends show on the main display alone, so that each throws once.
        let main = self.monitor.is_primary();
        if let Some(picture) = &mut self.picture {
            picture.visible = !covered;
            picture.tick(gpu, &mut self.simulation, [area[0], area[1]], frost && !covered, fighting, room, main, hint, now);
        }
    }

    /// A Ctrl-click at `point` in physical pixels on the shared desktop: a snowball into the picture there, if it is on
    /// this display and a fight is on. Returns whether it was taken.
    pub fn click_picture(&mut self, point: (i32, i32), now: f64) -> bool {
        let bounds = self.monitor.bounds;
        if point.0 < bounds.left || point.0 >= bounds.right || point.1 < bounds.top || point.1 >= bounds.bottom {
            return false;
        }
        let at = RECT { left: point.0, top: point.1, right: point.0, bottom: point.1 };
        let place = dip_rect(&self.monitor, &at);
        match &mut self.picture {
            Some(picture) => picture.click([place[0], place[1]], &mut self.simulation, now),
            None => false,
        }
    }

    /// Someone in the room hit someone: the snowmen in this display's wallpaper show it, on the main display alone.
    pub fn thrown(&mut self, from: &str, at: &str, me: &str) {
        if self.monitor.is_primary()
            && let Some(picture) = &mut self.picture
        {
            picture.thrown(from, at, me, &mut self.simulation);
        }
    }

    /// The friends this player hit in this display's wallpaper since this was last asked.
    pub fn take_hits(&mut self) -> Vec<String> {
        self.picture.as_mut().map(PictureSnow::take_hits).unwrap_or_default()
    }

    /// Whether snowmen walk this display's wallpaper.
    pub fn fighting(&self) -> bool {
        self.picture.as_ref().is_some_and(PictureSnow::fighting)
    }

    /// Puts the wallpaper's snow back under the icons, or under the overlay when that is in the wallpaper layer too,
    /// should something have come over it: Explorer lays a newly chosen wallpaper's window on top.
    pub fn raise_picture(&self, layer: &DesktopLayer) {
        let Some(picture) = &self.picture else { return };
        if !behind_needs_raise(picture.window(), layer.icons) {
            return;
        }
        log!("{}: the wallpaper's snow raised again", self.monitor.name);
        let above = self.overlay_behind().or(layer.icons).unwrap_or(HWND_TOP);
        unsafe {
            let _ = SetWindowPos(picture.window(), Some(above), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }

    /// The overlay, when it is in the desktop's wallpaper layer too: the picture's snow goes under it.
    pub fn overlay_behind(&self) -> Option<HWND> {
        self.layer.map(|_| self.overlay.0)
    }

    /// Reads the windows again at the next frame, as after another display handed over a window's snow.
    pub fn rewatch(&mut self) {
        self.windows_seen = 0;
    }

    /// The overlay's size in DIPs.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Physical pixels to a DIP across the overlay.
    pub fn pixels_per_point(&self) -> f32 {
        physical_size(&self.monitor).0 as f32 / self.size.0.max(1) as f32
    }

    pub fn wake(&mut self, now: i64) {
        self.next_due = self.next_due.min(now);
    }

    /// Wakes the display only if it rests, so one already drawing keeps its pace.
    pub fn stir(&mut self, now: i64) {
        if self.last_step == 0 {
            self.wake(now);
        }
    }

    pub fn resume(&mut self) {
        self.last_step = 0;
        self.next_due = 0;
    }

    pub fn show_in_screenshots(&self, shown: bool) {
        set_capture(self.overlay.0, shown);
    }

    /// Topmost windows opened later stack above; this puts the snow back on top of them, though still under open menus,
    /// tooltips and the shell's flyouts, as menus stay in front of the snow on a Mac.
    /// Behind windows, the snow is kept just under the desktop icons instead, and above live wallpapers
    /// like Lively's, which go into the same layer and land on top when they start later.
    /// Behind the taskbar, it is kept just under the display's taskbar, whose icons stay in front of the drift.
    pub fn raise(&self) {
        // A taskbar out of the topmost band, as under a full-screen app, would take the snow down with it.
        let topmost = |window: &HWND| unsafe { GetWindowLongPtrW(*window, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
        let taskbar = if self.behind_taskbar { self.taskbar_window().filter(topmost) } else { None };
        let popup = if self.layer.is_none() && taskbar.is_none() { lowest_open_popup(&self.monitor.bounds) } else { None };
        let above = match (self.layer, taskbar, popup) {
            (Some(layer), _, _) => layer.icons.unwrap_or(HWND_TOP),
            (None, Some(taskbar), _) => taskbar,
            (None, None, Some(popup)) => popup,
            (None, None, None) => HWND_TOPMOST,
        };
        // Several monitors share Progman: only one overlay can sit immediately under the icons. Raising every
        // overlay to that slot each second makes them shove each other and the snow blinks on one display or
        // another. Skip when we already hang under the icons with only our own overlays in between.
        if let Some(layer) = self.layer
            && !behind_needs_raise(self.overlay.0, layer.icons)
        {
            return;
        }
        if popup.is_some() && !behind_needs_raise(self.overlay.0, popup) {
            return;
        }
        unsafe {
            let _ = SetWindowPos(self.overlay.0, Some(above), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }

    /// Whether this display's taskbar, hiding itself where the snow lies, has come over the overlay, as it does when clicked.
    pub fn under_taskbar(&self) -> bool {
        self.layer.is_none()
            && !self.behind_taskbar
            && self.monitor.rect == self.monitor.bounds
            && (taskbar_above(self.overlay.0, self.taskbar_window())
                || taskbar_above(self.overlay.0, self.muelle_dock_hwnd())
                || taskbar_above(self.overlay.0, self.muelle_menubar_hwnd()))
    }

    /// This display's taskbar, looked for again once the one found is gone or elsewhere, and at most once a second
    /// while there is none.
    fn taskbar_window(&self) -> Option<HWND> {
        let bounds = &self.monitor.bounds;
        match self.taskbar_window.get() {
            (Some(window), _) if unsafe { IsWindow(Some(window)) }.as_bool() && on_display(window, bounds) => return Some(window),
            (None, Some(looked)) if looked.elapsed() < Duration::from_secs(1) => return None,
            _ => {}
        }
        let window = taskbar(bounds);
        self.taskbar_window.set((window, Some(Instant::now())));
        window
    }

    /// An overlay inside Explorer's wallpaper layer goes away with it when Explorer restarts.
    pub fn alive(&self) -> bool {
        unsafe { IsWindow(Some(self.overlay.0)).as_bool() }
    }

    pub fn behind_windows(&self) -> bool {
        self.layer.is_some()
    }

    fn poll_bridge(&mut self) -> Option<BridgeSnapshot> {
        if !self.is_primary {
            return None;
        }
        if self.bridge.is_none() {
            let should_try = self.bridge_retry_at.is_none_or(|t| t.elapsed() >= Duration::from_secs(2));
            if should_try {
                self.bridge_retry_at = Some(Instant::now());
                self.bridge = BridgeReader::open();
            }
        }
        self.bridge.as_ref().and_then(BridgeReader::read)
    }

    fn ipc_dock_frame(&self, s: BridgeSnapshot) -> Option<snowhush_core::geometry::Rect> {
        if s.dock_visible == 0 {
            return None;
        }
        let r = RECT { left: s.dock_rect[0], top: s.dock_rect[1], right: s.dock_rect[2], bottom: s.dock_rect[3] };
        if r.right - r.left < 16 || r.bottom - r.top < 16 {
            return None;
        }
        local_frame(&r, &self.monitor.rect, self.size)
    }

    fn ipc_dock_zone(&self, snap: Option<BridgeSnapshot>) -> Option<DockZone> {
        let frame = self.ipc_dock_frame(snap?)?;
        Some(DockZone { left: frame.x, right: frame.x + frame.width, top: frame.y + frame.height })
    }

    fn ipc_menubar_zone(&self, snap: Option<BridgeSnapshot>) -> Option<MenuBarZone> {
        let s = snap?;
        if s.menubar_visible == 0 {
            return None;
        }
        let r = RECT { left: s.menubar_rect[0], top: s.menubar_rect[1], right: s.menubar_rect[2], bottom: s.menubar_rect[3] };
        if r.right - r.left < 120 || r.bottom - r.top < 16 {
            return None;
        }
        let frame = local_frame(&r, &self.monitor.rect, self.size)?;
        let w = self.simulation.width();
        let left = (w * 0.235).max(frame.x + 120.0);
        let right = (w * 0.435).min(frame.x + frame.width - 120.0);
        if right - left < 80.0 {
            return None;
        }
        Some(MenuBarZone { left, right, bottom_y: frame.y, height: frame.height })
    }

    /// Universal Windows 10/11 Taskbar fallback so Santa & snowdrifts work even without Muelle/DriftDock visible.
    fn fallback_taskbar_zone(&self) -> Option<DockZone> {
        if !self.is_primary || self.layer.is_some() {
            return None;
        }
        if let Some(hwnd) = self.taskbar_window() {
            let mut rect = RECT::default();
            if unsafe { IsWindowVisible(hwnd) }.as_bool() && unsafe { GetWindowRect(hwnd, &mut rect) }.is_ok() {
                let bounds = &self.monitor.bounds;
                let showing = rect.bottom.min(bounds.bottom) - rect.top.max(bounds.top);
                if showing >= 20
                    && rect.bottom >= bounds.bottom - 4
                    && let Some(frame) = local_frame(&rect, &self.monitor.rect, self.size)
                {
                    let left = (frame.x + 120.0).min(frame.x + frame.width * 0.3);
                    let right = (frame.x + frame.width - 120.0).max(left + 120.0);
                    return Some(DockZone { left, right, top: frame.y + frame.height });
                }
            }
        }
        // Auto-hidden taskbar fallback: ground ledge along the bottom of the screen.
        let w = self.simulation.width();
        if w >= 400.0 {
            Some(DockZone { left: 140.0, right: w - 140.0, top: 2.0 })
        } else {
            None
        }
    }

    /// Polls left-click + Alt/Ctrl modifiers without installing any global mouse hook (0 lag, anti-cheat safe).
    fn poll_santa_input(&mut self, cursor: V2, dock_zone: Option<DockZone>) -> SantaInput {
        let left_down = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 };
        let clicked = left_down && !self.prev_left_down;
        self.prev_left_down = left_down;
        if !clicked {
            return SantaInput::default();
        }
        if cursor.x < 0.0 || cursor.x > self.size.0 as f32 || cursor.y < 0.0 || cursor.y > self.size.1 as f32 {
            return SantaInput::default();
        }
        let alt = unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 };
        let ctrl = unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 };
        let throw_snowball = alt || (ctrl && self.is_desktop_or_dock(cursor, dock_zone));
        SantaInput { left_clicked: true, throw_snowball }
    }

    /// True when the cursor is over the dock strip or empty Windows desktop (guards Ctrl+Click from firing inside browsers/IDEs).
    fn is_desktop_or_dock(&self, cursor: V2, dock_zone: Option<DockZone>) -> bool {
        if dock_zone.is_some_and(|d| cursor.y <= d.top + 130.0) {
            return true;
        }
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return false;
        }
        unsafe {
            let hwnd = WindowFromPoint(pt);
            if hwnd.is_invalid() {
                return false;
            }
            let root = GetAncestor(hwnd, GA_ROOT);
            [hwnd, root]
                .into_iter()
                .any(|w| matches!(class_name(w).as_str(), "SysListView32" | "SHELLDLL_DefView" | "WorkerW" | "Progman"))
        }
    }

    /// The pointer in overlay coordinates.
    fn cursor(&self) -> V2 {
        let mut point = POINT::default();
        if unsafe { GetCursorPos(&mut point) }.is_err() {
            return V2::new(-10_000.0, -10_000.0);
        }
        self.local(point.x as f32, point.y as f32)
    }

    /// A point in physical screen pixels in overlay coordinates: DIPs up from the bottom left of this display's work area.
    pub fn local(&self, x: f32, y: f32) -> V2 {
        let rect = &self.monitor.rect;
        let (width, height) = physical_size(&self.monitor);
        V2::new((x - rect.left as f32) * self.size.0 as f32 / width as f32, (rect.bottom as f32 - y) * self.size.1 as f32 / height as f32)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        let bounds = &self.monitor.bounds;
        x >= bounds.left as f32 && x < bounds.right as f32 && y >= bounds.top as f32 && y < bounds.bottom as f32
    }
}

/// Where `rect`, in physical pixels, lies on the display, in DIPs from its top left: left, top, right and bottom.
pub fn dip_rect(monitor: &Monitor, rect: &RECT) -> [f32; 4] {
    let scale = monitor.dpi.max(96) as f32 / 96.0;
    let (x, y) = (monitor.bounds.left, monitor.bounds.top);
    [(rect.left - x) as f32 / scale, (rect.top - y) as f32 / scale, (rect.right - x) as f32 / scale, (rect.bottom - y) as f32 / scale]
}

pub fn dip_size(monitor: &Monitor) -> (u32, u32) {
    let (width, height) = physical_size(monitor);
    let scale = monitor.dpi.max(96) as f32 / 96.0;
    ((width as f32 / scale).ceil() as u32, (height as f32 / scale).ceil() as u32)
}

fn physical_size(monitor: &Monitor) -> (i32, i32) {
    let rect = &monitor.rect;
    ((rect.right - rect.left).max(1), (rect.bottom - rect.top).max(1))
}

/// Wakes the snow loop through `wake` the moment a taskbar that hides itself comes over an overlay, as it does when
/// clicked. The loop doesn't read its messages between frames and would only raise the overlay at the next one, long
/// enough for the drift to blink out under the taskbar, so the windows' stacking is watched from a thread of its own.
/// Set when Windows has written another wallpaper's name: Settings changes it without telling the windows that listen
/// for SPI_SETDESKWALLPAPER, so its key is watched.
pub static WALLPAPER_SET: AtomicBool = AtomicBool::new(false);
/// True while any Windows media session (Spotify, YouTube, Chrome, etc.) is actively playing.
pub static MUSIC_PLAYING: AtomicBool = AtomicBool::new(false);

/// Watches Windows GlobalSystemMediaTransportControls in a quiet low-cost thread (polls every 1.2 s)
/// so Santa puts on his headphones and dances more while music plays!
pub fn watch_media() {
    let _ = std::thread::Builder::new().name("media watch".into()).spawn(|| {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        loop {
            let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
                std::thread::sleep(Duration::from_secs(5));
                continue;
            };
            let Ok(manager) = op.join() else {
                std::thread::sleep(Duration::from_secs(5));
                continue;
            };
            loop {
                let mut playing = false;
                if let Ok(sessions) = manager.GetSessions() {
                    let count = sessions.Size().unwrap_or(0);
                    for i in 0..count {
                        if let Ok(session) = sessions.GetAt(i)
                            && let Ok(info) = session.GetPlaybackInfo()
                            && let Ok(status) = info.PlaybackStatus()
                            && status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                        {
                            playing = true;
                            break;
                        }
                    }
                } else {
                    break;
                }
                MUSIC_PLAYING.store(playing, Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(1200));
            }
            MUSIC_PLAYING.store(false, Ordering::Relaxed);
            std::thread::sleep(Duration::from_secs(3));
        }
    });
}

pub fn watch_wallpaper(wake: isize) {
    let _ = std::thread::Builder::new().name("wallpaper key".into()).spawn(move || unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!("Control Panel\\Desktop"), None, KEY_NOTIFY, &mut key).is_err() {
            return;
        }
        while RegNotifyChangeKeyValue(key, true, REG_NOTIFY_CHANGE_LAST_SET, None, false).is_ok() {
            WALLPAPER_SET.store(true, Ordering::Relaxed);
            let _ = SetEvent(HANDLE(wake as _));
        }
    });
}

pub fn watch_taskbar(wake: isize) {
    static WAKE: AtomicIsize = AtomicIsize::new(0);
    unsafe extern "system" fn on_restack(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
        if overlays_over_hiding_taskbars().any(|(overlay, bounds)| {
            taskbar_above(overlay, taskbar(&bounds))
                || taskbar_above(overlay, muelle_dock_window(&bounds))
                || taskbar_above(overlay, muelle_menubar_window(&bounds))
        }) {
            let _ = unsafe { SetEvent(HANDLE(WAKE.load(Ordering::Relaxed) as _)) };
        }
    }
    WAKE.store(wake, Ordering::Relaxed);
    let _ = std::thread::Builder::new().name("taskbar".into()).spawn(|| unsafe {
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hooks = [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_REORDER].map(|event| SetWinEventHook(event, event, None, Some(on_restack), 0, 0, flags));
        if hooks.iter().all(|hook| hook.is_invalid()) {
            return;
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            DispatchMessageW(&message);
        }
    });
}

/// The overlays above windows that reach over their display's taskbar, as on displays whose taskbar hides itself and
/// while it rains, with each display's bounds. The hidden listener has the same class, but it isn't click-through.
fn overlays_over_hiding_taskbars() -> impl Iterator<Item = (HWND, RECT)> {
    let next = |previous: Option<HWND>| unsafe { FindWindowExW(None, previous, CLASS, None) }.ok();
    std::iter::successors(next(None), move |&window| next(Some(window))).filter_map(|window| unsafe {
        if GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 == 0 {
            return None;
        }
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let found = GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info).as_bool();
        let mut rect = RECT::default();
        let reaches = GetWindowRect(window, &mut rect).is_ok() && rect.bottom >= info.rcMonitor.bottom;
        (found && (info.rcWork == info.rcMonitor || reaches)).then_some((window, info.rcMonitor))
    })
}

/// The lowest of the menus, tooltips and shell flyouts open at the very top, which the snow goes just under:
/// menus and tooltips of any app, and any window of the shell's but its taskbars, since the shell's menus
/// come in classes that change between versions of Windows.
/// Only those above every other window count: some of the shell's stay showing further down, under the taskbar
/// among others, and going under one of those would leave the snow under the taskbar too. Click-through windows
/// are looked past: they are overlays like this one, such as AMD's, which keeps itself above everything.
fn lowest_open_popup(bounds: &RECT) -> Option<HWND> {
    let shell = unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.map_or(0, |taskbar| {
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(taskbar, Some(&mut process)) };
        process
    });
    let mut lowest = None;
    let mut top = Vec::new();
    let mut next = unsafe { GetTopWindow(None) }.ok();
    while let Some(window) = next {
        let extended = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
        if extended & WS_EX_TOPMOST.0 == 0 {
            break;
        }
        if unsafe { IsWindowVisible(window) }.as_bool() && !cloaked(window) {
            let class = class_name(window);
            let is_dock = is_muelle_dock(&class);
            let is_above = is_muelle_above(&class);
            // Ignore a Muelle dock belonging to a different monitor so it cannot push this overlay above menus/mascot.
            if is_dock && !on_display(window, bounds) {
                next = unsafe { GetWindow(window, GW_HWNDNEXT) }.ok();
                continue;
            }
            if extended & WS_EX_TRANSPARENT.0 == 0 || is_above || is_dock {
                let mut process = 0;
                unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
                let popup = class == "#32768"
                    || class == "tooltips_class32"
                    || class == "SnowhushMenu"
                    || is_above
                    || COVER_ONLY.contains(&class.as_str())
                    || (process == shell && class != "Shell_TrayWnd" && class != "Shell_SecondaryTrayWnd");
                if !is_above && !is_dock {
                    top.push((class, process));
                }
                if !popup {
                    break;
                }
                lowest = Some(window);
            }
        }
        next = unsafe { GetWindow(window, GW_HWNDNEXT) }.ok();
    }
    TOP_LOGGED.with_borrow_mut(|logged| {
        let seen = format!("{top:?} {}", lowest.is_some());
        if !top.is_empty() && *logged != seen {
            let names: Vec<String> = top.iter().map(|(class, process)| format!("{class} of {}", process_name(*process))).collect();
            log!("top windows: {}; snow {}", names.join(", "), if lowest.is_some() { "goes under the last menu" } else { "goes on top" });
            *logged = seen;
        }
    });
    lowest
}

/// Whether a behind-windows overlay must move: something other than our own overlays sits above it
/// before the desktop icons (a live wallpaper, a stray WorkerW, …), or the icons are not above it at all.
pub fn behind_needs_raise(overlay: HWND, icons: Option<HWND>) -> bool {
    unsafe {
        match icons {
            Some(icons) => {
                let mut window = overlay;
                while let Ok(above) = GetWindow(window, GW_HWNDPREV) {
                    if above == icons {
                        return false;
                    }
                    if !class_name(above).encode_utf16().eq(CLASS.as_wide().iter().copied()) {
                        return true;
                    }
                    window = above;
                }
                true
            }
            None => GetWindow(overlay, GW_HWNDPREV).is_ok(),
        }
    }
}

/// Whether the display's taskbar stands above the overlay.
fn taskbar_above(overlay: HWND, taskbar: Option<HWND>) -> bool {
    let Some(taskbar) = taskbar else {
        return false;
    };
    let mut window = overlay;
    unsafe {
        while let Ok(above) = GetWindow(window, GW_HWNDPREV) {
            if above == taskbar {
                return true;
            }
            window = above;
        }
    }
    false
}

/// The taskbar's ledge while it rains, apart from any window's.
const TASKBAR: WindowId = -2;
/// Muelle's dock ledge on this display.
const MUELLE_DOCK: WindowId = -3;

fn is_muelle_dock(class: &str) -> bool {
    matches!(
        class,
        "MuelleWindow"
            | "MuelleVisualWindow"
            | "MuelleDockMirror"
            | "MuelleMenuBar"
            | "MuelleMenuBarMirror"
            | "MuelleFlight"
            | "MuelleDesktopCorner"
    )
}

fn is_muelle_above(class: &str) -> bool {
    class.starts_with("Muelle") && !is_muelle_dock(class)
}

fn muelle_dock_window(bounds: &RECT) -> Option<HWND> {
    unsafe {
        let non_transparent = |w: &HWND| {
            let ex = GetWindowLongPtrW(*w, GWL_EXSTYLE) as u32;
            ex & WS_EX_TRANSPARENT.0 == 0 && on_display(*w, bounds)
        };
        let primary = FindWindowW(w!("MuelleWindow"), None).ok().filter(non_transparent);
        if primary.is_some() {
            return primary;
        }
        std::iter::successors(FindWindowExW(None, None, w!("MuelleDockMirror"), None).ok(), |&previous| {
            FindWindowExW(None, Some(previous), w!("MuelleDockMirror"), None).ok()
        })
        .find(non_transparent)
    }
}

fn muelle_menubar_window(bounds: &RECT) -> Option<HWND> {
    unsafe {
        let primary = FindWindowW(w!("MuelleMenuBar"), None).ok().filter(|w| on_display(*w, bounds));
        if primary.is_some() {
            return primary;
        }
        std::iter::successors(FindWindowExW(None, None, w!("MuelleMenuBarMirror"), None).ok(), |&previous| {
            FindWindowExW(None, Some(previous), w!("MuelleMenuBarMirror"), None).ok()
        })
        .find(|w| on_display(*w, bounds))
    }
}

/// The taskbar on the display with these bounds, if it has one.
fn taskbar(bounds: &RECT) -> Option<HWND> {
    unsafe {
        let primary = FindWindowW(w!("Shell_TrayWnd"), None).ok();
        let secondary = std::iter::successors(FindWindowExW(None, None, w!("Shell_SecondaryTrayWnd"), None).ok(), |&previous| {
            FindWindowExW(None, Some(previous), w!("Shell_SecondaryTrayWnd"), None).ok()
        });
        primary.into_iter().chain(secondary).find(|&window| on_display(window, bounds))
    }
}

/// Whether the window is on the display with these bounds.
fn on_display(window: HWND, bounds: &RECT) -> bool {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) }.as_bool() && info.rcMonitor == *bounds
}

fn create_overlay(rect: &RECT, shown_in_screenshots: bool) -> Result<HWND> {
    register_class()?;
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let window = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("Snowhush"),
            WS_POPUP,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        // A layered window stays invisible until it is given an opacity; WS_EX_TRANSPARENT then lets clicks through.
        SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA)?;
        set_capture(window, shown_in_screenshots);
        // With the taskbar set to hide itself, the overlay fills the whole display, and the shell would take it for a
        // full-screen app: notifications go quiet, and a maximized window in front reads as full screen and covers it.
        let _ = SetPropW(window, w!("NonRudeHWND"), Some(HANDLE(1 as *mut c_void)));
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        Ok(window)
    }
}

/// A child of the wallpaper layer, under the icons, so it needs neither click-through nor a place above other windows.
/// Screenshots can't leave it out: only top-level windows can be kept from capture.
pub fn create_behind(rect: &RECT, layer: &DesktopLayer) -> Result<HWND> {
    register_class()?;
    unsafe {
        let mut origin = POINT { x: rect.left, y: rect.top };
        let _ = ScreenToClient(layer.parent, &mut origin);
        let window = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            CLASS,
            w!("Snowhush"),
            WS_CHILD | WS_VISIBLE | WS_DISABLED,
            origin.x,
            origin.y,
            rect.right - rect.left,
            rect.bottom - rect.top,
            Some(layer.parent),
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?;
        // Unlayered, a child counts as opaque, and siblings under it stop drawing: Lively's wallpaper among them.
        SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA)?;
        if let Some(icons) = layer.icons {
            let _ = SetWindowPos(window, Some(icons), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        Ok(window)
    }
}

fn register_class() -> Result<()> {
    static REGISTER: Once = Once::new();
    let instance = unsafe { GetModuleHandleW(None)? };
    REGISTER.call_once(|| {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(overlay_procedure),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&class) };
    });
    Ok(())
}

fn set_capture(window: HWND, shown: bool) {
    unsafe {
        let _ = SetWindowDisplayAffinity(window, if shown { WDA_NONE } else { WDA_EXCLUDEFROMCAPTURE });
    }
}

unsafe extern "system" fn overlay_procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            DISPLAYS_CHANGED.set(true);
            LRESULT(0)
        }
        WM_SETTINGCHANGE if wparam.0 as u32 == SPI_SETWORKAREA.0 => {
            DISPLAYS_CHANGED.set(true);
            LRESULT(0)
        }
        WM_SETTINGCHANGE if wparam.0 as u32 == SPI_SETDESKWALLPAPER.0 => {
            BACKDROP_CHANGED.set(true);
            LRESULT(0)
        }
        WM_SYSCOLORCHANGE => {
            BACKDROP_CHANGED.set(true);
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Resolves a stable physical `(left, right, height, expanded)` span for Muelle's dock snow ledge.
/// Prevents mid-slide Smart-Hide heights from overwriting `rest`, and avoids jumping to the +44 px /
/// +69 px-per-side hover-expanded hitbox when waking directly into hover.
fn resolve_dock_span(
    raw_left: i32,
    raw_right: i32,
    showing: i32,
    bounds_left: i32,
    bounds_right: i32,
    scale: f32,
    stable_ms: u64,
    rest: &mut Option<(i32, i32, i32)>,
) -> Option<(i32, i32, i32, bool)> {
    if showing < (32.0 * scale) as i32 {
        return None;
    }
    let min_rest = (48.0 * scale) as i32;
    let max_rest = (96.0 * scale) as i32;
    let expanded = rest.map_or(showing > max_rest, |(_, _, rh)| showing > rh + (12.0 * scale) as i32);
    if !expanded && showing >= min_rest && showing <= max_rest && stable_ms >= 250 {
        *rest = Some((raw_left, raw_right, showing));
    }
    let (base_left, base_right, draw_h) = if expanded {
        if let Some((rl, rr, rh)) = *rest {
            (rl, rr, rh)
        } else {
            let pad_x = (56.0 * scale) as i32;
            let est_h = (showing - (44.0 * scale) as i32).clamp((54.0 * scale) as i32, (88.0 * scale) as i32);
            (raw_left + pad_x, raw_right - pad_x, est_h)
        }
    } else {
        (raw_left, raw_right, showing)
    };
    let inset = (16.0 * scale) as i32;
    let left = (base_left + inset).max(bounds_left + 8);
    let right = (base_right - inset).min(bounds_right - 8);
    if right - left < 60 {
        return None;
    }
    Some((left, right, draw_h, expanded))
}

#[cfg(test)]
mod mascot_display_tests;

#[cfg(test)]
mod dock_span_tests {
    use super::resolve_dock_span;

    #[test]
    fn hides_on_smart_hide_strip() {
        let mut rest = None;
        assert_eq!(resolve_dock_span(200, 2360, 2, 0, 2560, 1.0, 500, &mut rest), None);
        assert_eq!(rest, None);
    }

    #[test]
    fn ignores_mid_slide_for_resting_cache() {
        let mut rest = None;
        let mid = resolve_dock_span(200, 2360, 42, 0, 2560, 1.0, 16, &mut rest).unwrap();
        assert_eq!(mid.2, 42);
        assert_eq!(rest, None, "transient mid-slide height must not lock rest");
        let settled = resolve_dock_span(200, 2360, 76, 0, 2560, 1.0, 300, &mut rest).unwrap();
        assert_eq!(settled, (216, 2344, 76, false));
        assert_eq!(rest, Some((200, 2360, 76)));
    }

    #[test]
    fn keeps_resting_frame_on_expanded_wake() {
        let mut rest = Some((200, 2360, 76));
        let awake = resolve_dock_span(131, 2429, 120, 0, 2560, 1.0, 10, &mut rest).unwrap();
        assert_eq!(awake, (216, 2344, 76, true));
        assert_eq!(rest, Some((200, 2360, 76)));
    }

    #[test]
    fn clamps_overflowing_secondary_mirror_dock() {
        let mut rest = None;
        let m2 = resolve_dock_span(2500, 4540, 111, 2560, 4480, 1.0, 10, &mut rest).unwrap();
        assert_eq!(m2, (2572, 4468, 67, true));
    }
}
