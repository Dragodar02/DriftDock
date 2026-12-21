//! DriftDock seasonal presets, FX engine controls, universal cursors, and
//! Game & 3D Render Auto-Pause commands for the Tauri Settings GUI.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use driftdock_ipc::{
    DriftDockSettings, MascotKind, ParticleMode, SeasonPreset, cursors, custom_seasons_dir,
    list_custom_presets, load_settings, save_custom_preset, save_settings,
};
use serde::Serialize;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BUILTIN_IDS: [&str; 5] = ["winter", "autumn", "spring", "summer", "off"];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonsState {
    pub settings: DriftDockSettings,
    pub builtins: Vec<SeasonPreset>,
    pub custom_presets: Vec<SeasonPreset>,
    pub cursors_available: bool,
}

fn current_state_with(settings: DriftDockSettings) -> SeasonsState {
    SeasonsState {
        settings,
        builtins: SeasonPreset::builtins(),
        custom_presets: list_custom_presets(),
        cursors_available: cursors::find_winter_cursor_dir().is_some(),
    }
}

/// Builds a Muelle `config.json` patch matching `preset`'s glass material & universal icon tint.
fn dock_patch_for_preset(preset: &SeasonPreset) -> serde_json::Map<String, serde_json::Value> {
    let mut patch = serde_json::Map::new();
    let appearance = match preset.dock_appearance.as_str() {
        "liquidGlass" | "frosted" | "clear" | "dark" | "light" | "auto" => {
            preset.dock_appearance.as_str()
        }
        _ => "auto",
    };
    patch.insert(
        "appearance".to_owned(),
        serde_json::Value::String(appearance.to_owned()),
    );
    if preset.apply_icon_tint && !preset.icon_tint.trim().is_empty() {
        patch.insert("iconTiles".to_owned(), serde_json::Value::Bool(true));
        patch.insert(
            "iconTileStyle".to_owned(),
            serde_json::Value::String("tinted".to_owned()),
        );
        patch.insert(
            "iconTint".to_owned(),
            serde_json::Value::String(preset.icon_tint.trim().to_owned()),
        );
    } else if preset.id == "off" {
        patch.insert("iconTiles".to_owned(), serde_json::Value::Bool(false));
        patch.insert("iconTint".to_owned(), serde_json::Value::String(String::new()));
    } else if !preset.apply_icon_tint {
        patch.insert("iconTiles".to_owned(), serde_json::Value::Bool(false));
    }
    patch
}

fn ensure_fx_running() {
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

fn apply_side_effects(
    settings: &DriftDockSettings,
    sync_dock_appearance: bool,
    sync_cursors: bool,
) -> Result<(), String> {
    if sync_dock_appearance {
        let patch = dock_patch_for_preset(&settings.active);
        muelle_config::update_preferences(&muelle_config::default_path(), patch)
            .map_err(|error| error.to_string())?;
    }

    if sync_cursors && settings.active.winter_cursors {
        if let Some(dir) = cursors::find_winter_cursor_dir() {
            cursors::apply_winter_cursors(&dir).map_err(|error| error.to_string())?;
        }
    } else if sync_cursors && cursors::backup_path().is_file() {
        let _ = cursors::restore_default_cursors();
    }

    if settings.fx_enabled {
        ensure_fx_running();
    }
    muelle_shell::dock_link::notify_config_changed();
    Ok(())
}

/// Syncs the chosen Dock language into `DriftDockSettings` so `driftdock-fx` switches live too.
pub fn sync_language(language: &str) {
    let mut current = load_settings();
    let normalized = language.trim().to_ascii_lowercase();
    if current.language != normalized {
        current.language = normalized;
        current.revision = current.revision.saturating_add(1);
        let _ = save_settings(&current);
    }
}

fn sanitize_custom_id(raw: &str) -> String {
    let filtered: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let collapsed = filtered.trim_matches('-').to_owned();
    let base = if collapsed.is_empty() {
        "custom-season".to_owned()
    } else {
        collapsed
    };
    if BUILTIN_IDS.contains(&base.as_str()) {
        format!("custom-{base}")
    } else {
        base
    }
}

fn custom_preset_path(id: &str) -> PathBuf {
    let safe = sanitize_custom_id(id);
    custom_seasons_dir().join(format!("{safe}.json"))
}

#[tauri::command]
pub async fn get_driftdock_settings() -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(|| Ok(current_state_with(load_settings())))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn save_driftdock_settings(
    mut settings: DriftDockSettings,
    sync_dock_appearance: Option<bool>,
) -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let prev = load_settings();
        let mut sync_dock = sync_dock_appearance.unwrap_or(false);
        if settings.auto_season && !prev.auto_season {
            let cal = driftdock_ipc::current_calendar_season_id();
            if let Some(preset) = SeasonPreset::builtin_by_id(cal) {
                settings.apply_preset(preset);
                sync_dock = true;
            }
        }
        settings.revision = prev.revision.max(settings.revision).saturating_add(1);
        settings.active.intensity = settings.active.intensity.min(100);
        settings.mascot_config.scale = settings.mascot_config.scale.clamp(65, 150);
        settings.mascot_config.speed = settings.mascot_config.speed.clamp(50, 160);
        settings.mascot_config.rotate_minutes = settings.mascot_config.rotate_minutes.clamp(1, 1440);
        if settings.active.particle_mode == ParticleMode::None
            && settings.mascot_config.resolve(settings.active.mascot, 0) == MascotKind::None
            && !settings.active.garland
            && !settings.active.aurora
            && !settings.active.countdown
        {
            settings.fx_enabled = false;
        }
        save_settings(&settings).map_err(|error| error.to_string())?;
        apply_side_effects(&settings, sync_dock, settings.active.winter_cursors != prev.active.winter_cursors)?;
        Ok(current_state_with(settings))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn apply_season_preset(season_id: String) -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let preset = SeasonPreset::builtin_by_id(&season_id)
            .or_else(|| {
                list_custom_presets()
                    .into_iter()
                    .find(|p| p.id.eq_ignore_ascii_case(&season_id))
            })
            .ok_or_else(|| format!("unknown season preset: {season_id}"))?;

        let mut settings = load_settings();
        settings.apply_preset(preset);
        save_settings(&settings).map_err(|error| error.to_string())?;
        apply_side_effects(&settings, true, true)?;
        Ok(current_state_with(settings))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn save_custom_season_preset(mut preset: SeasonPreset) -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let name = preset.name.trim().to_owned();
        if name.is_empty() {
            return Err("empty_name".to_owned());
        }
        let raw_id = if preset.id.trim().is_empty() {
            name.clone()
        } else {
            preset.id.clone()
        };
        preset.id = sanitize_custom_id(&raw_id);
        preset.name = name;
        preset.intensity = preset.intensity.min(100);
        save_custom_preset(&preset).map_err(|error| error.to_string())?;

        let mut settings = load_settings();
        settings.apply_preset(preset);
        save_settings(&settings).map_err(|error| error.to_string())?;
        apply_side_effects(&settings, true, true)?;
        Ok(current_state_with(settings))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn delete_custom_season_preset(season_id: String) -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if BUILTIN_IDS.contains(&season_id.trim().to_ascii_lowercase().as_str()) {
            return Err("cannot_delete_builtin".to_owned());
        }
        let path = custom_preset_path(&season_id);
        if path.is_file() {
            fs::remove_file(&path).map_err(|error| error.to_string())?;
        }
        Ok(current_state_with(load_settings()))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn import_custom_season_json(raw_json: String) -> Result<SeasonsState, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let trimmed = raw_json.trim().trim_start_matches('\u{feff}');
        if trimmed.is_empty() {
            return Err("empty".to_owned());
        }
        let mut preset: SeasonPreset =
            serde_json::from_str(trimmed).map_err(|_| "invalid".to_owned())?;
        if preset.name.trim().is_empty() {
            preset.name = "Custom Season".to_owned();
        }
        let raw_id = if preset.id.trim().is_empty() {
            preset.name.clone()
        } else {
            preset.id.clone()
        };
        preset.id = sanitize_custom_id(&raw_id);
        preset.intensity = preset.intensity.min(100);
        save_custom_preset(&preset).map_err(|error| error.to_string())?;

        let mut settings = load_settings();
        settings.apply_preset(preset);
        save_settings(&settings).map_err(|error| error.to_string())?;
        apply_side_effects(&settings, true, true)?;
        Ok(current_state_with(settings))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn export_custom_season_json(preset: SeasonPreset) -> Result<String, String> {
    serde_json::to_string_pretty(&preset).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_ids_never_collide_with_builtins() {
        assert_eq!(sanitize_custom_id("Winter"), "custom-winter");
        assert_eq!(sanitize_custom_id("  Cyber Frost! "), "cyber-frost");
        assert_eq!(sanitize_custom_id(""), "custom-season");
    }

    #[test]
    fn dock_patch_reflects_season_appearance_and_tint() {
        let winter_default = dock_patch_for_preset(&SeasonPreset::winter());
        assert_eq!(winter_default.get("appearance"), Some(&serde_json::json!("liquidGlass")));
        assert_eq!(winter_default.get("iconTiles"), Some(&serde_json::json!(false)));

        let mut winter_tinted = SeasonPreset::winter();
        winter_tinted.apply_icon_tint = true;
        let tinted = dock_patch_for_preset(&winter_tinted);
        assert_eq!(tinted.get("iconTiles"), Some(&serde_json::json!(true)));
        assert_eq!(tinted.get("iconTileStyle"), Some(&serde_json::json!("tinted")));
        assert_eq!(tinted.get("iconTint"), Some(&serde_json::json!("#7DD3FC")));

        let off = dock_patch_for_preset(&SeasonPreset::off());
        assert_eq!(off.get("appearance"), Some(&serde_json::json!("auto")));
        assert_eq!(off.get("iconTiles"), Some(&serde_json::json!(false)));
    }
}
