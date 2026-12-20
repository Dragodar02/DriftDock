//! DriftDock seasonal bridge, localized Season menu, universal icon-tint applicator,
//! and companion `driftdock-fx.exe` process lifecycle manager.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use driftdock_ipc::{
    BRIDGE_FLAG_DOCK_EXPANDED, BridgeSnapshot, BridgeWriter, DriftDockSettings, SeasonPreset,
    cursors,
};
use muelle_config::{Appearance, Config, IconTileStyle, Language};
use windows::Win32::Foundation::RECT;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct SeasonLabels {
    pub header: &'static str,
    pub winter: &'static str,
    pub autumn: &'static str,
    pub spring: &'static str,
    pub summer: &'static str,
    pub off: &'static str,
}

#[must_use]
pub fn season_labels(lang: Language) -> SeasonLabels {
    match lang {
        Language::Uk => SeasonLabels {
            header: "Сезон DriftDock",
            winter: "Зима (Сніг і Дід Мороз)",
            autumn: "Осінь (Листя і Лисичка)",
            spring: "Весна (Сакура і Котик)",
            summer: "Літо (Дощ і Жабка)",
            off: "Вимкнути ефекти",
        },
        Language::Pl => SeasonLabels {
            header: "Sezon DriftDock",
            winter: "Zima (Śnieg i Mikołaj)",
            autumn: "Jesień (Liście i Lis)",
            spring: "Wiosna (Sakura i Kotek)",
            summer: "Lato (Deszcz i Żabka)",
            off: "Wyłącz efekty",
        },
        Language::Ru => SeasonLabels {
            header: "Сезон DriftDock",
            winter: "Зима (Снег и Дед Мороз)",
            autumn: "Осень (Листья и Лисичка)",
            spring: "Весна (Сакура и Котик)",
            summer: "Лето (Дождь и Лягушка)",
            off: "Выключить эффекты",
        },
        Language::De => SeasonLabels {
            header: "DriftDock Saison",
            winter: "Winter (Schnee & Santa)",
            autumn: "Herbst (Laub & Fuchs)",
            spring: "Frühling (Sakura & Katze)",
            summer: "Sommer (Regen & Frosch)",
            off: "Effekte aus",
        },
        _ => SeasonLabels {
            header: "DriftDock Season",
            winter: "Winter (Snow & Santa)",
            autumn: "Autumn (Leaves & Fox)",
            spring: "Spring (Blossom & Cat)",
            summer: "Summer (Rain & Frog)",
            off: "Effects Off",
        },
    }
}

pub struct DriftBridge {
    writer: Option<BridgeWriter>,
    settings: DriftDockSettings,
    last_snap: BridgeSnapshot,
}

impl DriftBridge {
    #[must_use]
    pub fn new() -> Self {
        let mut settings = driftdock_ipc::load_settings();
        if settings.auto_season {
            let cal_id = driftdock_ipc::current_calendar_season_id();
            if !settings.active_season.eq_ignore_ascii_case(cal_id)
                && let Some(preset) = SeasonPreset::builtin_by_id(cal_id)
            {
                settings.apply_preset(preset);
                let _ = driftdock_ipc::save_settings(&settings);
            }
        }
        let writer = BridgeWriter::create();
        let bridge = Self {
            writer,
            settings,
            last_snap: BridgeSnapshot::default(),
        };
        if bridge.settings.fx_enabled {
            ensure_fx_running();
        }
        bridge
    }

    #[cfg(test)]
    #[must_use]
    pub fn new_inactive() -> Self {
        Self {
            writer: None,
            settings: DriftDockSettings::default(),
            last_snap: BridgeSnapshot::default(),
        }
    }

    #[must_use]
    pub fn active_season(&self) -> &str {
        &self.settings.active_season
    }

    pub fn reload_settings(&mut self) {
        self.settings = driftdock_ipc::load_settings();
        if self.settings.fx_enabled {
            ensure_fx_running();
        }
    }

    /// Switches to a built-in or custom season preset, updates universal dock glass/icon tint,
    /// toggles optional winter cursors, saves settings, and notifies `driftdock-fx` via IPC.
    pub fn switch_season(&mut self, season_id: &str, dock_cfg: &mut Config) -> bool {
        let preset = SeasonPreset::builtin_by_id(season_id).or_else(|| {
            driftdock_ipc::list_custom_presets()
                .into_iter()
                .find(|p| p.id.eq_ignore_ascii_case(season_id))
        });
        let Some(preset) = preset else {
            return false;
        };
        self.settings.apply_preset(preset);
        let _ = driftdock_ipc::save_settings(&self.settings);

        apply_season_to_dock_config(&self.settings.active, dock_cfg);

        if self.settings.active.winter_cursors {
            if let Some(dir) = cursors::find_winter_cursor_dir() {
                let _ = cursors::apply_winter_cursors(&dir);
            }
        } else {
            // Only restore if a DriftDock cursor backup exists from a prior winter toggle.
            if cursors::backup_path().is_file() {
                let _ = cursors::restore_default_cursors();
            }
        }

        if self.settings.fx_enabled {
            ensure_fx_running();
        }
        self.last_snap.settings_rev = self.settings.revision;
        self.last_snap.heartbeat_ms = now_ms();
        if let Some(w) = &self.writer {
            w.publish(self.last_snap);
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    pub fn publish_frame(
        &mut self,
        dock_rect: Option<RECT>,
        menubar_rect: Option<RECT>,
        hover_x: f32,
        hover_amount: f32,
        hover_max_lift: f32,
        hover_radius_dip: u16,
        expanded: bool,
        dock_visible: bool,
        weather_condition: u8,
        weather_is_night: u8,
    ) {
        let snap = BridgeSnapshot {
            dock_pid: std::process::id(),
            flags: if expanded { BRIDGE_FLAG_DOCK_EXPANDED } else { 0 },
            dock_rect: dock_rect.map_or([0; 4], |r| [r.left, r.top, r.right, r.bottom]),
            menubar_rect: menubar_rect.map_or([0; 4], |r| [r.left, r.top, r.right, r.bottom]),
            hover_x,
            hover_amount,
            hover_max_lift,
            hover_radius_dip,
            heartbeat_ms: now_ms(),
            settings_rev: self.settings.revision,
            dock_visible: u8::from(dock_visible && dock_rect.is_some()),
            menubar_visible: u8::from(menubar_rect.is_some()),
            request_quit: 0,
            weather_condition,
            weather_is_night,
            season_palette: driftdock_ipc::season_palette_index(
                &self.settings.active_season,
                self.settings.active.particle_mode,
            ),
            ..Default::default()
        };
        self.last_snap = snap;
        if let Some(w) = &self.writer {
            w.publish(snap);
        }
    }

    /// Signals `driftdock-fx` to shut down cleanly alongside the dock.
    pub fn signal_quit(&mut self) {
        self.last_snap.request_quit = 1;
        self.last_snap.dock_visible = 0;
        self.last_snap.menubar_visible = 0;
        self.last_snap.heartbeat_ms = now_ms();
        if let Some(w) = &self.writer {
            w.publish(self.last_snap);
        }
    }
}

/// Applies universal seasonal dock glass & icon tile tint (works for every user's apps!).
pub fn apply_season_to_dock_config(preset: &SeasonPreset, cfg: &mut Config) {
    cfg.appearance = match preset.dock_appearance.as_str() {
        "liquidGlass" => Appearance::LiquidGlass,
        "frosted" => Appearance::Frosted,
        "clear" => Appearance::Clear,
        "dark" => Appearance::Dark,
        "light" => Appearance::Light,
        _ => Appearance::Auto,
    };
    if preset.apply_icon_tint && !preset.icon_tint.trim().is_empty() {
        cfg.icon_tiles = true;
        cfg.icon_tile_style = IconTileStyle::Tinted;
        cfg.icon_tint = preset.icon_tint.clone();
    } else if preset.id == "off" {
        cfg.icon_tiles = false;
        cfg.icon_tint.clear();
    } else {
        cfg.icon_tiles = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn season_applies_universal_glass_and_icon_tint() {
        let mut cfg = Config::default();
        apply_season_to_dock_config(&SeasonPreset::winter(), &mut cfg);
        assert_eq!(cfg.appearance, Appearance::LiquidGlass);
        assert!(!cfg.icon_tiles);

        let mut tinted = SeasonPreset::winter();
        tinted.apply_icon_tint = true;
        apply_season_to_dock_config(&tinted, &mut cfg);
        assert!(cfg.icon_tiles);
        assert_eq!(cfg.icon_tile_style, IconTileStyle::Tinted);
        assert_eq!(cfg.icon_tint, "#7DD3FC");

        apply_season_to_dock_config(&SeasonPreset::off(), &mut cfg);
        assert_eq!(cfg.appearance, Appearance::Auto);
        assert!(!cfg.icon_tiles);
        assert!(cfg.icon_tint.is_empty());
    }

    #[test]
    fn season_labels_localized_for_five_languages() {
        for lang in [Language::Uk, Language::Pl, Language::Ru, Language::De, Language::En] {
            let l = season_labels(lang);
            assert!(!l.header.is_empty() && !l.winter.is_empty() && !l.off.is_empty());
        }
    }
}

/// Launches sibling `driftdock-fx.exe` if present (single-instance mutex inside FX prevents duplicates).
pub fn ensure_fx_running() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    let fx = dir.join("driftdock-fx.exe");
    if fx.is_file() && !driftdock_ipc::fx_running() {
        let _ = Command::new(fx).creation_flags(CREATE_NO_WINDOW).spawn();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}
