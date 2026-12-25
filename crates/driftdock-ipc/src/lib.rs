//! Shared IPC bridge, seasonal presets, autopilot configuration, and cursor switcher for DriftDock.
//!
//! Used by `apps/dock`, `apps/fx`, and `apps/settings` so all three processes share one
//! compile-time-verified ABI and JSON settings schema.

pub mod cursors;

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::sync::atomic::{AtomicU64, Ordering, fence};

use serde::{Deserialize, Serialize};

#[cfg(windows)]
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
#[cfg(windows)]
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, OpenFileMappingW, PAGE_READWRITE,
    UnmapViewOfFile,
};
#[cfg(windows)]
use windows::core::w;

pub const BRIDGE_MAGIC: u32 = 0x4452_4654; // "DRFT"
pub const BRIDGE_VERSION: u32 = 2;

/// Avoid starting a new process for each settings slider sample. The FX
/// process still owns the single-instance check if two launches race.
#[cfg(windows)]
pub fn fx_running() -> bool {
    use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    unsafe {
        let Ok(handle) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("Local\\DriftDockFx")) else {
            return false;
        };
        let _ = CloseHandle(handle);
        true
    }
}

/// Compact weather codes streamed over IPC from `apps/dock` to `apps/fx` for Live Weather Sync.
pub const WEATHER_NONE: u8 = 0;
pub const WEATHER_CLEAR: u8 = 1;
pub const WEATHER_CLOUDY: u8 = 2;
pub const WEATHER_RAIN: u8 = 3;
pub const WEATHER_SNOW: u8 = 4;
pub const WEATHER_STORM: u8 = 5;

/// Seasonal palette indices shared by top garland / night-sky shaders.
pub const PALETTE_WINTER: u8 = 0;
pub const PALETTE_AUTUMN: u8 = 1;
pub const PALETTE_SPRING: u8 = 2;
pub const PALETTE_SUMMER: u8 = 3;

/// Which falling atmospheric particle engine is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ParticleMode {
    #[default]
    Snow,
    Autumn,
    Blossom,
    Rain,
    None,
}

/// Which interactive desktop mascot is active on the dock/taskbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MascotKind {
    #[default]
    Santa,
    Fox,
    Cat,
    Frog,
    Ghost,
    Chameleon,
    Bee,
    Hedgehog,
    Penguin,
    None,
}

/// A complete seasonal theme preset (built-in or user-authored custom JSON).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SeasonPreset {
    pub id: String,
    pub name: String,
    /// Muelle appearance material: "liquidGlass", "frosted", "clear", "dark", "light", "auto".
    pub dock_appearance: String,
    /// Whether to apply `icon_tint` to dock icon tiles when activating this season.
    pub apply_icon_tint: bool,
    /// Universal `#rrggbb` tint applied to every user icon tile when `apply_icon_tint` is true.
    pub icon_tint: String,
    pub particle_mode: ParticleMode,
    /// Particle intensity (0..=100).
    pub intensity: u32,
    pub snow_on_windows: bool,
    pub settle_ground: bool,
    pub melt_snow: bool,
    pub adaptive_fps: bool,
    pub mascot: MascotKind,
    pub interactive_snowballs: bool,
    pub garland: bool,
    pub aurora: bool,
    pub countdown: bool,
    pub winter_cursors: bool,
}

impl Default for SeasonPreset {
    fn default() -> Self {
        Self::winter()
    }
}

impl SeasonPreset {
    #[must_use]
    pub fn winter() -> Self {
        Self {
            id: "winter".into(),
            name: "Winter".into(),
            dock_appearance: "liquidGlass".into(),
            apply_icon_tint: false,
            icon_tint: "#7DD3FC".into(),
            particle_mode: ParticleMode::Snow,
            intensity: 55,
            snow_on_windows: true,
            settle_ground: true,
            melt_snow: true,
            adaptive_fps: true,
            mascot: MascotKind::Santa,
            interactive_snowballs: true,
            garland: true,
            aurora: true,
            countdown: true,
            winter_cursors: false,
        }
    }

    #[must_use]
    pub fn autumn() -> Self {
        Self {
            id: "autumn".into(),
            name: "Autumn".into(),
            dock_appearance: "frosted".into(),
            apply_icon_tint: false,
            icon_tint: "#F59E0B".into(),
            particle_mode: ParticleMode::Autumn,
            intensity: 50,
            snow_on_windows: true,
            settle_ground: true,
            melt_snow: true,
            adaptive_fps: true,
            mascot: MascotKind::Fox,
            interactive_snowballs: false,
            garland: true,
            aurora: false,
            countdown: false,
            winter_cursors: false,
        }
    }

    #[must_use]
    pub fn spring() -> Self {
        Self {
            id: "spring".into(),
            name: "Spring".into(),
            dock_appearance: "liquidGlass".into(),
            apply_icon_tint: false,
            icon_tint: "#F9A8D4".into(),
            particle_mode: ParticleMode::Blossom,
            intensity: 45,
            snow_on_windows: true,
            settle_ground: true,
            melt_snow: true,
            adaptive_fps: true,
            mascot: MascotKind::Cat,
            interactive_snowballs: false,
            garland: true,
            aurora: false,
            countdown: false,
            winter_cursors: false,
        }
    }

    #[must_use]
    pub fn summer() -> Self {
        Self {
            id: "summer".into(),
            name: "Summer".into(),
            dock_appearance: "clear".into(),
            apply_icon_tint: false,
            icon_tint: "#38BDF8".into(),
            particle_mode: ParticleMode::Rain,
            intensity: 35,
            snow_on_windows: true,
            settle_ground: false,
            melt_snow: true,
            adaptive_fps: true,
            mascot: MascotKind::Frog,
            interactive_snowballs: false,
            garland: false,
            aurora: true,
            countdown: false,
            winter_cursors: false,
        }
    }

    #[must_use]
    pub fn off() -> Self {
        Self {
            id: "off".into(),
            name: "Off".into(),
            dock_appearance: "auto".into(),
            apply_icon_tint: false,
            icon_tint: String::new(),
            particle_mode: ParticleMode::None,
            intensity: 0,
            snow_on_windows: false,
            settle_ground: false,
            melt_snow: true,
            adaptive_fps: true,
            mascot: MascotKind::None,
            interactive_snowballs: false,
            garland: false,
            aurora: false,
            countdown: false,
            winter_cursors: false,
        }
    }

    #[must_use]
    pub fn builtins() -> Vec<Self> {
        vec![Self::winter(), Self::autumn(), Self::spring(), Self::summer(), Self::off()]
    }

    #[must_use]
    pub fn builtin_by_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "winter" => Some(Self::winter()),
            "autumn" => Some(Self::autumn()),
            "spring" => Some(Self::spring()),
            "summer" => Some(Self::summer()),
            "off" => Some(Self::off()),
            _ => None,
        }
    }
}

/// Built-in Game & 3D Render Auto-Pause configuration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AutopilotConfig {
    pub enabled: bool,
    pub pause_on_d3d_fullscreen: bool,
    pub pause_in_games: bool,
    pub pause_in_3d_apps: bool,
    pub games: Vec<String>,
    pub render_apps: Vec<String>,
}

impl Default for AutopilotConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            pause_on_d3d_fullscreen: true,
            pause_in_games: true,
            pause_in_3d_apps: true,
            games: vec![
                "cs2",
                "VALORANT-Win64-Shipping",
                "FortniteClient-Win64-Shipping",
                "r5apex",
                "Overwatch",
                "cod",
                "TslGame",
                "RainbowSix",
                "League of Legends",
                "RDR2",
                "witcher3",
                "Cyberpunk2077",
                "Stalker2-Win64-Shipping",
                "EscapeFromTarkov",
                "helldivers2",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            render_apps: vec![
                "blender",
                "maya",
                "ZBrush",
                "UnrealEditor",
                "Adobe Substance 3D Painter",
                "toolbag",
                "Adobe Premiere Pro",
                "MarvelousDesigner",
                "RizomUV",
                "houdini",
                "Cinema 4D",
                "3dsmax",
                "Unity",
                "AfterFX",
                "Resolve",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CharacterMode {
    #[default]
    BySeason,
    Fixed,
    Rotate,
    Daily,
    SeasonalMix,
    Off,
}

pub const CHARACTERS: &[MascotKind] = &[MascotKind::Santa, MascotKind::Fox, MascotKind::Cat, MascotKind::Penguin, MascotKind::Hedgehog, MascotKind::Bee, MascotKind::Chameleon, MascotKind::Ghost, MascotKind::Frog];

impl MascotConfig {
    pub fn resolve(&self, seasonal: MascotKind, unix_seconds: u64) -> MascotKind {
        match self.character_mode {
            CharacterMode::BySeason => seasonal,
            CharacterMode::Daily => {
                let day = (unix_seconds / 86400) as u32;
                let seed = day.wrapping_mul(2654435761);
                CHARACTERS[((seed ^ (seed >> 16)) as usize) % CHARACTERS.len()]
            }
            CharacterMode::SeasonalMix => {
                use MascotKind::*;
                let day=unix_seconds/86400;
                let october = {
                    #[cfg(windows)]
                    { unsafe { windows::Win32::System::SystemInformation::GetLocalTime().wMonth == 10 } }
                    #[cfg(not(windows))]
                    { false }
                };
                match seasonal {
                    Fox if october => Ghost,
                    Santa if day%2==1 => Penguin,
                    Fox if day%2==1 => Hedgehog,
                    Cat if day%2==1 => Bee,
                    Frog if day%2==1 => Chameleon,
                    _=>seasonal
                }
            }
            CharacterMode::Fixed => self.fixed_character,
            CharacterMode::Off => MascotKind::None,
            CharacterMode::Rotate => {
                let slot = unix_seconds / (60 * u64::from(self.rotate_minutes.clamp(1, 1440)));
                CHARACTERS[slot as usize % CHARACTERS.len()]
            }
        }
    }
}

/// Extensible mascot appearance & behavior customization (works across all built-in and future characters).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MascotConfig {
    pub character_mode: CharacterMode,
    pub fixed_character: MascotKind,
    pub rotate_minutes: u32,
    pub disabled_characters: Vec<MascotKind>,
    /// Stable, qualified ids (e.g. "fox.burrow").
    pub disabled_skills: Vec<String>,
    /// Short-lived one-shot command from Settings. Ignored at startup.
    pub preview_skill: String,
    pub preview_at: u64,
    /// Character visual scale in percent (`65..=150`, default `100`).
    pub scale: u32,
    /// Movement and animation tempo in percent (`50..=160`, default `100`).
    pub speed: u32,
    /// Render twinkling magical stars & soft halo behind the active mascot.
    pub magic_aura: bool,
    /// Star aura palette id: `"holiday"`, `"frost"`, `"gold"`, `"aurora"`, `"sakura"`.
    pub aura_style: String,
    /// Show lightweight speech bubbles above mascots that support them.
    pub speech_bubbles: bool,
    /// Allow Santa's high-speed sprint -> rolling snowball -> explosive pop animation.
    pub snowball_roll: bool,
    /// Allow Santa's reindeer sleigh trips up to the top menu bar.
    pub sleigh_flights: bool,
}

impl Default for MascotConfig {
    fn default() -> Self {
        Self {
            character_mode: CharacterMode::BySeason,
            fixed_character: MascotKind::Santa,
            rotate_minutes: 15,
            disabled_characters: Vec::new(),
            disabled_skills: Vec::new(),
            preview_skill: String::new(),
            preview_at: 0,
            scale: 100,
            speed: 100,
            magic_aura: true,
            aura_style: "holiday".into(),
            speech_bubbles: true,
            snowball_roll: true,
            sleigh_flights: true,
        }
    }
}

/// Maps `MascotConfig::aura_style` to a compact shader palette code (`0..=4`).
#[must_use]
pub fn aura_style_index(style: &str) -> u8 {
    match style.trim().to_ascii_lowercase().as_str() {
        "frost" => 1,
        "gold" => 2,
        "aurora" => 3,
        "sakura" => 4,
        _ => 0,
    }
}

/// Master persisted DriftDock settings stored at `%APPDATA%\DriftDock\settings.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DriftDockSettings {
    pub revision: u64,
    pub fx_enabled: bool,
    pub active_season: String,
    pub active: SeasonPreset,
    pub autopilot: AutopilotConfig,
    /// Extensible character customization (size, speed, star aura style, speech & actions).
    pub mascot_config: MascotConfig,
    /// Optional explicit UI language override ("auto", "uk", "en", "pl", "ru", "de").
    pub language: String,
    /// Automatically choose Winter / Spring / Summer / Autumn by calendar month.
    pub auto_season: bool,
    /// Synchronize active falling particles with real-world weather from the Dock's weather module.
    pub weather_sync: bool,
    /// Register global Win32 hotkey (`Ctrl+Alt+P`) to pause/resume atmospheric overlay.
    pub pause_hotkey_enabled: bool,
    /// Allow atmospheric overlay (snow, mascot, garland) to appear in screenshots & screen recordings.
    pub show_in_screenshots: bool,
    /// Restrict the atmospheric FX overlay (snow, drifts, tree, mascot) to the primary display only.
    pub primary_monitor_only: bool,
}

impl Default for DriftDockSettings {
    fn default() -> Self {
        Self {
            revision: 1,
            fx_enabled: true,
            active_season: "winter".into(),
            active: SeasonPreset::winter(),
            autopilot: AutopilotConfig::default(),
            mascot_config: MascotConfig::default(),
            language: "auto".into(),
            auto_season: false,
            weather_sync: false,
            pause_hotkey_enabled: true,
            show_in_screenshots: false,
            primary_monitor_only: false,
        }
    }
}

/// Maps calendar month (`1..=12`) to the built-in seasonal preset id.
#[must_use]
pub const fn calendar_season_id(month: u32) -> &'static str {
    match month {
        3..=5 => "spring",
        6..=8 => "summer",
        9..=11 => "autumn",
        _ => "winter",
    }
}

/// Returns the built-in season id matching the current local Windows calendar month.
#[must_use]
pub fn current_calendar_season_id() -> &'static str {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::GetLocalTime;
        let st = unsafe { GetLocalTime() };
        calendar_season_id(u32::from(st.wMonth))
    }
    #[cfg(not(windows))]
    {
        "winter"
    }
}

/// Maps season id + particle mode to a compact shader palette index (`PALETTE_*`).
#[must_use]
pub fn season_palette_index(season_id: &str, mode: ParticleMode) -> u8 {
    match season_id.trim().to_ascii_lowercase().as_str() {
        "autumn" => PALETTE_AUTUMN,
        "spring" => PALETTE_SPRING,
        "summer" => PALETTE_SUMMER,
        "winter" => PALETTE_WINTER,
        _ => match mode {
            ParticleMode::Autumn => PALETTE_AUTUMN,
            ParticleMode::Blossom => PALETTE_SPRING,
            ParticleMode::Rain => PALETTE_SUMMER,
            ParticleMode::Snow | ParticleMode::None => PALETTE_WINTER,
        },
    }
}

/// Resolves effective particle mode when Live Weather Sync is enabled.
#[must_use]
pub const fn weather_override_mode(condition: u8, fallback: ParticleMode) -> ParticleMode {
    match condition {
        WEATHER_SNOW => ParticleMode::Snow,
        WEATHER_RAIN | WEATHER_STORM => ParticleMode::Rain,
        _ => fallback,
    }
}

impl DriftDockSettings {
    /// Selects a built-in or custom preset by id and increments revision.
    /// Preserves the user's `apply_icon_tint` opt-in when switching built-in seasons so custom icons stay untouched.
    pub fn apply_preset(&mut self, mut preset: SeasonPreset) {
        let is_builtin = matches!(preset.id.as_str(), "winter" | "autumn" | "spring" | "summer");
        if is_builtin {
            preset.apply_icon_tint = self.active.apply_icon_tint;
        }
        self.fx_enabled = preset.id != "off"
            && (preset.particle_mode != ParticleMode::None
                || self.mascot_config.resolve(preset.mascot, 0) != MascotKind::None
                || preset.garland
                || preset.aurora
                || preset.countdown);
        self.active_season = preset.id.clone();
        self.active = preset;
        self.revision = self.revision.saturating_add(1);
    }
}

/// Standard DriftDock config root (`%APPDATA%\DriftDock`).
#[must_use]
#[cfg(target_os = "macos")]
pub fn config_dir() -> PathBuf {
    std::env::home_dir().expect("macOS home directory").join("Library/Application Support/DriftDock")
}

#[must_use]
#[cfg(not(target_os = "macos"))]
pub fn config_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("DriftDock")
    } else {
        PathBuf::from(".").join("DriftDock")
    }
}

#[must_use]
pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

#[must_use]
pub fn custom_seasons_dir() -> PathBuf {
    config_dir().join("seasons")
}

/// Loads `DriftDockSettings` from `path`, returning defaults if missing or corrupt.
#[must_use]
pub fn load_settings_from(path: &Path) -> DriftDockSettings {
    let Ok(bytes) = fs::read(path) else {
        return DriftDockSettings::default();
    };
    if let Ok(settings) =
        serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
    {
        return settings;
    }
    let defaults = DriftDockSettings::default();
    let _ = recover_settings(path, &bytes, &defaults);
    defaults
}

fn settings_lock(path: &Path) -> std::io::Result<fs::File> {
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("json.lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn recover_settings(
    path: &Path,
    original: &[u8],
    defaults: &DriftDockSettings,
) -> std::io::Result<()> {
    use std::io::Write;
    let _guard = settings_lock(path)?;
    if fs::read(path)? != original {
        return Ok(());
    }
    for i in 0..1000 {
        let ext = if i == 0 {
            "json.corrupt".to_owned()
        } else {
            format!("json.corrupt.{i}")
        };
        match fs::File::create_new(path.with_extension(ext)) {
            Ok(mut backup) => {
                backup.write_all(original)?;
                backup.sync_all()?;
                return write_settings(path, defaults);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("Too many settings backups"))
}

#[must_use]
pub fn load_settings() -> DriftDockSettings {
    load_settings_from(&settings_path())
}

/// Atomically writes `settings` (tmp + rename) so concurrent readers never see partial JSON.
pub fn save_settings_to(path: &Path, settings: &DriftDockSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let _guard = settings_lock(path)?;
    write_settings(path, settings)
}

fn write_settings(path: &Path, settings: &DriftDockSettings) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json.as_bytes())?;
    fs::rename(&tmp, path)
}

pub fn save_settings(settings: &DriftDockSettings) -> std::io::Result<()> {
    save_settings_to(&settings_path(), settings)
}

/// Lists all valid custom `SeasonPreset` JSON files from `dir`.
#[must_use]
pub fn list_custom_presets_in(dir: &Path) -> Vec<SeasonPreset> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json"))
            && let Ok(txt) = fs::read_to_string(&p)
            && let Ok(preset) = serde_json::from_str::<SeasonPreset>(&txt)
            && !preset.id.trim().is_empty()
        {
            out.push(preset);
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

#[must_use]
pub fn list_custom_presets() -> Vec<SeasonPreset> {
    list_custom_presets_in(&custom_seasons_dir())
}

/// Saves a user custom preset under `dir/<safe-id>.json`.
pub fn save_custom_preset_in(dir: &Path, preset: &SeasonPreset) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let safe_id: String = preset
        .id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let stem = if safe_id.is_empty() { "custom".to_string() } else { safe_id.to_lowercase() };
    let path = dir.join(format!("{stem}.json"));
    let json = serde_json::to_string_pretty(preset).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json.as_bytes())?;
    let _ = fs::remove_file(&path);
    fs::rename(&tmp, &path)?;
    Ok(path)
}

pub fn save_custom_preset(preset: &SeasonPreset) -> std::io::Result<PathBuf> {
    save_custom_preset_in(&custom_seasons_dir(), preset)
}

// ============================================================================
// Lock-Free Seqlock Shared-Memory Bridge (Dock -> FX Engine)
// ============================================================================

/// Live geometric and state snapshot published by `apps/dock` and read by `apps/fx` every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct BridgeSnapshot {
    pub magic: u32,
    pub version: u32,
    pub dock_pid: u32,
    pub flags: u32,
    /// Resting dock rect in physical screen pixels: [left, top, right, bottom].
    pub dock_rect: [i32; 4],
    /// Top menu bar rect in physical screen pixels: [left, top, right, bottom].
    pub menubar_rect: [i32; 4],
    /// Live dock hover magnification state (physical pixels + 0..1 amount).
    pub hover_x: f32,
    pub hover_amount: f32,
    pub hover_max_lift: f32,
    /// Monotonically increasing timestamp (ms) for liveness detection.
    pub heartbeat_ms: u64,
    /// Matches `DriftDockSettings.revision` so `apps/fx` reloads settings immediately on change.
    pub settings_rev: u64,
    pub dock_visible: u8,
    pub menubar_visible: u8,
    pub request_quit: u8,
    pub weather_condition: u8,
    pub weather_is_night: u8,
    pub season_palette: u8,
    /// Magnifier radius in DIPs; older v2 writers left these two bytes zero.
    pub hover_radius_dip: u16,
}

pub const BRIDGE_FLAG_DOCK_EXPANDED: u32 = 1 << 0;

#[cfg(windows)]
#[repr(C)]
struct SharedMemoryBlock {
    seq: AtomicU64,
    data: BridgeSnapshot,
}

#[cfg(windows)]
pub struct BridgeWriter {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}

#[cfg(windows)]
unsafe impl Send for BridgeWriter {}

#[cfg(windows)]
impl BridgeWriter {
    pub fn create() -> Option<Self> {
        unsafe {
            let size = std::mem::size_of::<SharedMemoryBlock>() as u32;
            let handle = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                size,
                w!("Local\\DriftDockBridge_v1"),
            )
            .ok()?;
            let view = MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, size as usize);
            if view.Value.is_null() {
                let _ = CloseHandle(handle);
                return None;
            }
            Some(Self { handle, view })
        }
    }

    /// Publishes `snap` using a lock-free seqlock (odd = write in progress, even = consistent).
    pub fn publish(&self, mut snap: BridgeSnapshot) {
        snap.magic = BRIDGE_MAGIC;
        snap.version = BRIDGE_VERSION;
        unsafe {
            let block = &mut *(self.view.Value as *mut SharedMemoryBlock);
            let s = block.seq.load(Ordering::Relaxed);
            block.seq.store(s.wrapping_add(1) | 1, Ordering::Release);
            fence(Ordering::SeqCst);
            std::ptr::write_volatile(&raw mut block.data, snap);
            fence(Ordering::SeqCst);
            block.seq.store(s.wrapping_add(2) & !1, Ordering::Release);
        }
    }
}

#[cfg(windows)]
impl Drop for BridgeWriter {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(windows)]
pub struct BridgeReader {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}

#[cfg(windows)]
unsafe impl Send for BridgeReader {}

#[cfg(windows)]
impl BridgeReader {
    pub fn open() -> Option<Self> {
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_READ.0, false, w!("Local\\DriftDockBridge_v1")).ok()?;
            let size = std::mem::size_of::<SharedMemoryBlock>();
            let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, size);
            if view.Value.is_null() {
                let _ = CloseHandle(handle);
                return None;
            }
            Some(Self { handle, view })
        }
    }

    /// Reads a consistent `BridgeSnapshot` without locking (retries up to 4 times if writer is mid-update).
    #[must_use]
    pub fn read(&self) -> Option<BridgeSnapshot> {
        unsafe {
            let block = &*(self.view.Value as *const SharedMemoryBlock);
            for _ in 0..4 {
                let s1 = block.seq.load(Ordering::Acquire);
                if s1 & 1 != 0 {
                    std::hint::spin_loop();
                    continue;
                }
                let snap = std::ptr::read_volatile(&raw const block.data);
                fence(Ordering::Acquire);
                let s2 = block.seq.load(Ordering::Acquire);
                if s1 == s2 && snap.magic == BRIDGE_MAGIC && snap.version == BRIDGE_VERSION {
                    return Some(snap);
                }
            }
            None
        }
    }
}

#[cfg(windows)]
impl Drop for BridgeReader {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_presets_cover_all_four_seasons_plus_off() {
        let all = SeasonPreset::builtins();
        assert_eq!(all.len(), 5);
        assert_eq!(SeasonPreset::builtin_by_id("winter").map(|p| p.particle_mode), Some(ParticleMode::Snow));
        assert_eq!(SeasonPreset::builtin_by_id("autumn").map(|p| p.particle_mode), Some(ParticleMode::Autumn));
        assert_eq!(SeasonPreset::builtin_by_id("spring").map(|p| p.particle_mode), Some(ParticleMode::Blossom));
        assert_eq!(SeasonPreset::builtin_by_id("summer").map(|p| p.particle_mode), Some(ParticleMode::Rain));
        assert_eq!(SeasonPreset::builtin_by_id("off").map(|p| p.particle_mode), Some(ParticleMode::None));
        assert_eq!(SeasonPreset::winter().mascot, MascotKind::Santa);
        assert_eq!(SeasonPreset::autumn().mascot, MascotKind::Fox);
        assert_eq!(SeasonPreset::spring().mascot, MascotKind::Cat);
        assert_eq!(SeasonPreset::summer().mascot, MascotKind::Frog);
        assert_eq!(calendar_season_id(12), "winter");
        assert_eq!(calendar_season_id(4), "spring");
        assert_eq!(calendar_season_id(7), "summer");
        assert_eq!(calendar_season_id(10), "autumn");
        assert_eq!(weather_override_mode(WEATHER_SNOW, ParticleMode::Autumn), ParticleMode::Snow);
        assert_eq!(weather_override_mode(WEATHER_RAIN, ParticleMode::Snow), ParticleMode::Rain);
        assert_eq!(weather_override_mode(WEATHER_CLEAR, ParticleMode::Blossom), ParticleMode::Blossom);
    }

    #[test]
    fn character_modes_survive_seasons_and_json_roundtrip() {
        let mut settings: DriftDockSettings = serde_json::from_str(r#"{"mascotConfig":{"speed":120}}"#).unwrap();
        assert_eq!(settings.mascot_config.resolve(MascotKind::Cat, 0), MascotKind::Cat);
        settings.mascot_config.character_mode = CharacterMode::Fixed;
        settings.mascot_config.fixed_character = MascotKind::Fox;
        settings.mascot_config.disabled_skills.push("fox.stalk".into());
        settings.apply_preset(SeasonPreset::winter());
        let serialized = serde_json::to_string(&settings).unwrap();
        let mut decoded: DriftDockSettings = serde_json::from_str(&serialized).unwrap();
        assert_eq!(decoded.mascot_config, settings.mascot_config);
        let config = &mut decoded.mascot_config;
        assert_eq!(config.resolve(decoded.active.mascot, 0), MascotKind::Fox);
        config.character_mode = CharacterMode::Rotate;
        config.rotate_minutes = 0;
        for (i, &kind) in CHARACTERS.iter().enumerate() {
            assert_eq!(config.resolve(MascotKind::None, i as u64 * 60), kind);
        }
        config.character_mode = CharacterMode::Off;
        assert_eq!(config.resolve(MascotKind::Cat, 0), MascotKind::None);
    }

    #[test]
    fn old_settings_and_season_changes_keep_mascot_preferences() {
        let mut cfg: DriftDockSettings = serde_json::from_str(r#"{"revision":7}"#).unwrap();
        assert_eq!(cfg.mascot_config, MascotConfig::default());
        cfg.mascot_config.speed = 125;
        cfg.mascot_config.aura_style = "sakura".into();
        cfg.active.apply_icon_tint = true;
        for preset in [SeasonPreset::spring(), SeasonPreset::summer(), SeasonPreset::autumn(), SeasonPreset::winter()] {
            cfg.apply_preset(preset);
            assert!(cfg.active.apply_icon_tint);
            assert_eq!(cfg.mascot_config.speed, 125);
            assert_eq!(aura_style_index(&cfg.mascot_config.aura_style), 4);
        }
        let json = serde_json::to_value(&cfg).unwrap();
        assert_eq!(json["mascotConfig"]["auraStyle"], "sakura");
    }

    #[test]
    fn settings_and_custom_presets_round_trip_and_handle_corruption() -> std::io::Result<()> {
        let tmp = std::env::temp_dir().join(format!("driftdock-ipc-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let settings_file = tmp.join("settings.json");

        let mut cfg = DriftDockSettings::default();
        cfg.apply_preset(SeasonPreset::spring());
        cfg.language = "uk".into();
        save_settings_to(&settings_file, &cfg)?;

        let loaded = load_settings_from(&settings_file);
        assert_eq!(loaded.active_season, "spring");
        assert_eq!(loaded.active.particle_mode, ParticleMode::Blossom);
        assert_eq!(loaded.language, "uk");
        assert_eq!(loaded.revision, 2);

        // Corrupt JSON gracefully falls back to defaults
        fs::write(&settings_file, b"{corrupt")?;
        let fallback = load_settings_from(&settings_file);
        assert_eq!(fallback.active_season, "winter");
        assert_eq!(fs::read(settings_file.with_extension("json.corrupt"))?, b"{corrupt");
        assert!(serde_json::from_slice::<DriftDockSettings>(&fs::read(&settings_file)?).is_ok());

        // Custom preset save + list
        let seasons_dir = tmp.join("seasons");
        let mut custom = SeasonPreset::winter();
        custom.id = "cyber-frost".into();
        custom.name = "Cyber Frost".into();
        custom.icon_tint = "#38BDF8".into();
        save_custom_preset_in(&seasons_dir, &custom)?;
        let list = list_custom_presets_in(&seasons_dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "cyber-frost");

        let _ = fs::remove_dir_all(&tmp);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn shared_memory_seqlock_bridge_round_trip() {
        let writer = BridgeWriter::create().expect("create bridge writer");
        let reader = BridgeReader::open().expect("open bridge reader");

        let snap = BridgeSnapshot {
            dock_pid: std::process::id(),
            dock_rect: [300, 1360, 2260, 1432],
            menubar_rect: [0, 0, 2560, 28],
            hover_x: 1280.0,
            hover_amount: 0.85,
            hover_max_lift: 26.0,
            heartbeat_ms: 42_000,
            settings_rev: 7,
            dock_visible: 1,
            menubar_visible: 1,
            ..Default::default()
        };
        writer.publish(snap);

        let got = reader.read().expect("read bridge snapshot");
        assert_eq!(got.magic, BRIDGE_MAGIC);
        assert_eq!(got.dock_rect, [300, 1360, 2260, 1432]);
        assert_eq!(got.menubar_rect, [0, 0, 2560, 28]);
        assert!((got.hover_x - 1280.0).abs() < 0.01);
        assert_eq!(got.settings_rev, 7);
        assert_eq!(got.dock_visible, 1);
    }
}
