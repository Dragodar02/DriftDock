//! Muelle settings: a separate process that exists only while its window is
//! open. It edits the configuration file and tells the dock to reload it.
//!
//! With `--update` it only refreshes cached release metadata, without a window.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod diagnostics;
#[cfg(target_os = "windows")]
mod navigation;
mod releases;
#[cfg(target_os = "windows")]
mod search;
#[cfg(target_os = "windows")]
mod seasons;
#[cfg(target_os = "windows")]
mod wallpapers;
#[cfg(target_os = "windows")]
mod weather;
#[cfg(target_os = "windows")]
mod weather_cities;
#[cfg(target_os = "windows")]
mod weather_locality;

#[cfg(target_os = "windows")]
use std::{env, io, path::PathBuf, process::Command};

#[cfg(target_os = "windows")]
use muelle_config::Config;
#[cfg(target_os = "windows")]
use muelle_shell::{autostart, dock_link, launcher};
#[cfg(target_os = "windows")]
use serde::Serialize;
#[cfg(target_os = "windows")]
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};

/// The dock is installed next to this app (supports both `driftdock.exe` and `muelle.exe`).
#[cfg(target_os = "windows")]
fn dock_exe() -> io::Result<PathBuf> {
    let current = env::current_exe()?;
    let drift = current.with_file_name("driftdock.exe");
    if drift.is_file() {
        Ok(drift)
    } else {
        Ok(current.with_file_name("muelle.exe"))
    }
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn get_config() -> Config {
    muelle_config::load_at_startup(&muelle_config::default_path())
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Writes a front-end failure to `muelle.log`, so problems the window
/// recovers from quietly still leave a trace for bug reports. Input is
/// trimmed and kept to one line: the log must not grow from a runaway caller.
#[cfg(target_os = "windows")]
#[tauri::command]
fn log_frontend_error(context: String, message: String) {
    let one_line = |text: &str, limit: usize| -> String {
        text.chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(limit)
            .collect()
    };
    muelle_shell::log::line(&format!(
        "settings: {}: {}",
        one_line(&context, 80),
        one_line(&message, 400)
    ));
}

/// The defaults live in `muelle-config`; the window asks for them to reset.
#[cfg(target_os = "windows")]
#[tauri::command]
fn default_config() -> Config {
    Config::default()
}

#[cfg(target_os = "windows")]
#[tauri::command]
async fn set_config(
    patch: serde_json::Map<String, serde_json::Value>,
    preview_mascot: Option<bool>,
) -> Result<Config, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let preview_mascot =
            preview_mascot.unwrap_or(false) && patch.contains_key("mascotCharacter");
        let language_update = patch
            .get("language")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let config = muelle_config::update_preferences(&muelle_config::default_path(), patch)
            .map_err(|error| {
                muelle_shell::log::line(&format!("guardar ajustes: {error}"));
                error.to_string()
            })?;
        if let Some(lang) = language_update {
            seasons::sync_language(&lang);
        }
        dock_link::notify_config_changed_with_preview(preview_mascot);
        Ok(config)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Read-only animation preference for the Settings view. Windows remains
/// the source of truth; the dock owns status-item preference notifications.
#[cfg(target_os = "windows")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WindowsPreferences {
    animations: bool,
    displays: Vec<DisplayChoice>,
}

#[cfg(target_os = "windows")]
#[derive(Serialize)]
struct DisplayChoice {
    id: String,
    name: String,
    width: i32,
    height: i32,
    primary: bool,
}

#[cfg(target_os = "windows")]
#[tauri::command]
async fn windows_preferences() -> Result<WindowsPreferences, String> {
    tauri::async_runtime::spawn_blocking(|| WindowsPreferences {
        animations: muelle_shell::system::animations_enabled(),
        displays: muelle_shell::system::displays::connected()
            .into_iter()
            .map(|display| DisplayChoice {
                id: display.id,
                name: display.name,
                width: display.monitor.screen.right - display.monitor.screen.left,
                height: display.monitor.screen.bottom - display.monitor.screen.top,
                primary: display.primary,
            })
            .collect(),
    })
    .await
    .map_err(|error| error.to_string())
}

/// The page of Windows Settings with that switch: "Animation effects" on
/// Windows 11, "Show animations in Windows" on Windows 10.
#[cfg(target_os = "windows")]
#[tauri::command]
fn open_animation_settings() -> Result<(), String> {
    let page = if muelle_shell::system::is_windows_11() {
        "ms-settings:easeofaccess-visualeffects"
    } else {
        "ms-settings:easeofaccess-display"
    };
    launcher::open(page).map_err(|error| error.to_string())
}

/// Asks for the folder the dock shows as a menu, opened at `current`;
/// `None` if the user cancels. The dialog runs on its own thread, so the
/// window keeps drawing behind it.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn pick_folder(
    window: tauri::WebviewWindow,
    current: Option<String>,
) -> Result<Option<String>, String> {
    let owner = window
        .hwnd()
        .map(|hwnd| hwnd.0 as isize)
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        muelle_shell::folder::pick(owner, current.as_deref())
    })
    .await
    .map_err(|error| error.to_string())
}

/// An app, shortcut or file for the menu bar clock to open. `apps` and `all`
/// name the dialog's file types in the language Settings shows.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn pick_clock_target(
    window: tauri::WebviewWindow,
    current: Option<String>,
    apps: String,
    all: String,
) -> Result<Option<String>, String> {
    let owner = window
        .hwnd()
        .map(|hwnd| hwnd.0 as isize)
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        muelle_shell::folder::pick_file(owner, current.as_deref(), &apps, &all)
    })
    .await
    .map_err(|error| error.to_string())
}

#[cfg(target_os = "windows")]
#[tauri::command]
async fn get_autostart() -> Result<bool, String> {
    let dock = dock_exe().map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        Ok(
            autostart::enabled_for(&dock.to_string_lossy()).unwrap_or_else(|error| {
                muelle_shell::log::line(&format!(
                    "no se pudo consultar el inicio automático: {error}"
                ));
                // The cached choice still lets Settings open if the scheduler
                // service is unavailable. An explicit change reports its error.
                autostart::is_enabled()
            }),
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(target_os = "windows")]
#[tauri::command]
async fn set_autostart(enabled: bool) -> Result<(), String> {
    let dock = dock_exe().map_err(|error| error.to_string())?;
    let target = enabled.then(|| dock.to_string_lossy().into_owned());
    tauri::async_runtime::spawn_blocking(move || {
        autostart::set(target.as_deref()).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn check_update() -> Option<releases::Notice> {
    tauri::async_runtime::spawn_blocking(releases::check)
        .await
        .ok()
        .flatten()
}

#[tauri::command]
async fn update_shown(version: String) {
    let _ = tauri::async_runtime::spawn_blocking(move || releases::acknowledge(&version)).await;
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn open_release_notes(tag: String) -> Result<(), String> {
    let url = releases::page(&tag).ok_or("Invalid release tag")?;
    launcher::open(&url).map_err(|error| error.to_string())
}

/// A fixed destination: this command cannot launch arbitrary frontend input.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn open_repository() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        launcher::open("https://github.com/Dragodar02/DriftDock").map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// A small data URI, never a path or screenshot of the user's desktop.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn wallpaper_preview(window: tauri::WebviewWindow) -> Option<String> {
    let hwnd = window.hwnd().ok()?.0 as isize;
    tauri::async_runtime::spawn_blocking(move || {
        data_uri(muelle_shell::imagery::wallpaper_preview(hwnd)?)
    })
    .await
    .ok()
    .flatten()
}

/// A picture as a data URI, which the window may show.
#[cfg(target_os = "windows")]
fn data_uri(image: muelle_shell::icons::IconImage) -> Option<String> {
    use base64::Engine;
    let mut rgba = image.bgra;
    for pixel in rgba.as_chunks_mut::<4>().0 {
        // The pixels are premultiplied; PNG keeps straight color and alpha.
        let alpha = u32::from(pixel[3]);
        pixel.swap(0, 2);
        for value in &mut pixel[..3] {
            *value = (u32::from(*value) * 255)
                .checked_div(alpha)
                .unwrap_or(0)
                .min(255) as u8;
        }
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(&rgba).ok()?;
    }
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Asks for a picture for the menu bar's icon and keeps a copy of it, whose
/// path it returns; `None` if the user cancels. A picture that breaks the
/// rules shown beside the button is refused with its `Problem` code.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn pick_menu_icon(
    window: tauri::WebviewWindow,
    current: Option<String>,
    images: String,
) -> Result<Option<String>, String> {
    let owner = window
        .hwnd()
        .map(|hwnd| hwnd.0 as isize)
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(picked) = muelle_shell::folder::pick_image(owner, &images) else {
            return Ok(None);
        };
        muelle_shell::menu_icon::import(
            std::path::Path::new(&picked),
            current.as_deref().map(std::path::Path::new),
        )
        .map(|copy| Some(copy.to_string_lossy().into_owned()))
        .map_err(|problem| problem.code().to_owned())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// The chosen picture, to show in the window.
#[cfg(target_os = "windows")]
#[tauri::command]
async fn menu_icon_preview(path: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        data_uri(muelle_shell::menu_icon::load(std::path::Path::new(&path), 64).ok()?)
    })
    .await
    .ok()
    .flatten()
}

#[cfg(target_os = "windows")]
const UPDATE_ARG: &str = "--update";

#[cfg(target_os = "windows")]
async fn update_in_background(app: AppHandle) {
    let _ = check_update().await;
    if app.get_webview_window("main").is_none() {
        app.exit(0);
    }
}

/// Opens the Settings window, or brings it forward if it is open.
#[cfg(target_os = "windows")]
fn show_window(app: &AppHandle, point: Option<(i32, i32)>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let Some(config) = app.config().app.windows.first() else {
        return;
    };
    match WebviewWindowBuilder::from_config(app, config)
        .and_then(|window| window.visible(false).build())
    {
        Ok(window) => {
            search::install_shortcut_capture(&window);
            if let Some((x, y)) = point
                && let Some(monitor) =
                    muelle_shell::system::monitor_at(windows::Win32::Foundation::POINT { x, y })
            {
                // Move while hidden; querying again accommodates a DPI change.
                for _ in 0..2 {
                    if let Ok(size) = window.outer_size() {
                        let width = monitor.work_right - monitor.work_left;
                        let height = monitor.work_bottom - monitor.work_top;
                        let x = monitor.work_left + ((width - size.width as i32) / 2).max(0);
                        let y = monitor.work_top + ((height - size.height as i32) / 2).max(0);
                        if let Err(error) = window.set_position(tauri::PhysicalPosition::new(x, y))
                        {
                            muelle_shell::log::line(&format!("settings: colocar ventana: {error}"));
                            break;
                        }
                    }
                }
            }
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(error) => eprintln!("muelle-settings: {error}"),
    }
}

#[cfg(target_os = "windows")]
fn main() {
    muelle_config::migrate_legacy_folder();
    let background = env::args().any(|arg| arg == UPDATE_ARG);
    // The Start menu entry opens this app: it also brings back a dock the user quit.
    if !background
        && !dock_link::is_running()
        && let Err(error) = dock_exe().and_then(|dock| Command::new(dock).spawn())
    {
        eprintln!("muelle-settings: no se pudo abrir el dock: {error}");
    }
    let result = tauri::Builder::default()
        // First, so a second launch exits before doing anything else.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            let section = search::section_from(args.iter().cloned());
            // The open window checks for updates itself; a background update
            // started meanwhile has nothing to do.
            if !args.iter().any(|arg| arg == UPDATE_ARG) {
                let weather = args.iter().any(|arg| arg == navigation::WEATHER_ARG);
                if weather {
                    app.state::<navigation::Navigation>().request_weather();
                }
                show_window(app, navigation::display_point(&args));
                // A window just opened reads the section for itself.
                if let Some(section) = section {
                    let _ = app.emit("show-section", section);
                }
                if weather {
                    let _ = app.emit(navigation::EVENT, ());
                }
            }
        }))
        .manage(navigation::Navigation::new(
            env::args().any(|arg| arg == navigation::WEATHER_ARG),
        ))
        .manage(weather::LocationRequest::default())
        .manage(weather_cities::CitySearch::default())
        .setup(move |app| {
            if background {
                tauri::async_runtime::spawn(update_in_background(app.handle().clone()));
            } else {
                show_window(
                    app.handle(),
                    navigation::display_point(&env::args().collect::<Vec<_>>()),
                );
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            log_frontend_error,
            navigation::settings_target,
            default_config,
            set_config,
            get_autostart,
            set_autostart,
            windows_preferences,
            open_animation_settings,
            pick_folder,
            pick_clock_target,
            pick_menu_icon,
            menu_icon_preview,
            check_update,
            update_shown,
            open_release_notes,
            open_repository,
            diagnostics::diagnostics,
            diagnostics::import_settings,
            weather::locate_weather,
            weather_cities::search_weather_cities,
            weather::cancel_weather_location,
            weather::open_weather_location_settings,
            weather::open_weather_attribution,
            wallpaper_preview,
            wallpapers::wallpaper_selection,
            wallpapers::apply_wallpaper,
            search::search_status,
            search::suspend_search_hotkey,
            search::rebuild_search_index,
            search::clear_search_history,
            search::initial_section,
            seasons::get_driftdock_settings,
            seasons::save_driftdock_settings,
            seasons::apply_season_preset,
            seasons::save_custom_season_preset,
            seasons::delete_custom_season_preset,
            seasons::import_custom_season_json,
            seasons::export_custom_season_json,
            wallpapers::slideshow::wallpaper_slideshow,
            wallpapers::slideshow::set_wallpaper_slideshow
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("muelle-settings: {error}");
    }
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}
