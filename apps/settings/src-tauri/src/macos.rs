//! One process, one Tauri event loop. AppKit owns panels and calls the scene synchronously.
use driftdock_fx::{
    metal::{self, Frame, Quad, Scene},
    santa::DockZone,
};
use driftdock_ipc::{DriftDockSettings, SeasonPreset};
use muelle_config::DockPosition;
use std::{
    ffi::c_void,
    sync::{LazyLock, Mutex, OnceLock},
};
use tauri::{AppHandle, Manager};

#[path = "../../../../crates/muelle-search/src/calc.rs"]
mod calc;
#[path = "mac_weather.rs"]
mod weather;
#[path = "weather_cities.rs"]
mod weather_cities;

// Bound the native field input and copy the formatted answer into the caller's buffer.
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_calculate(
    input: *const std::ffi::c_char,
    dest: *mut u8,
    capacity: usize,
) -> bool {
    if input.is_null() || dest.is_null() {
        return false;
    }
    let Ok(input) = unsafe { std::ffi::CStr::from_ptr(input) }.to_str() else {
        return false;
    };
    if input.len() > 2048 {
        return false;
    }
    let Some(value) = calc::evaluate(input) else {
        return false;
    };
    let result = calc::format(value);
    if result.len() >= capacity {
        return false;
    }
    unsafe {
        dest.copy_from_nonoverlapping(result.as_ptr(), result.len());
        *dest.add(result.len()) = 0;
    }
    true
}

static APP: OnceLock<AppHandle> = OnceLock::new();
static SETTINGS: LazyLock<Mutex<DriftDockSettings>> =
    LazyLock::new(|| Mutex::new(driftdock_ipc::load_settings()));

unsafe extern "C" {
    fn dd_start(side: i32) -> bool;
    fn dd_side(side: i32);
    #[cfg(test)]
    fn dd_compare(items: *const Quad, count: usize, pixels: *mut u8) -> i32;
}

fn side(p: DockPosition) -> i32 {
    match p {
        DockPosition::Left => -1,
        DockPosition::Right => 1,
        DockPosition::Bottom => 0,
    }
}

#[tauri::command]
fn preferences() -> Result<(DriftDockSettings, DockPosition, Vec<SeasonPreset>), String> {
    let dock = muelle_config::load(&muelle_config::default_path())
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    Ok((
        SETTINGS.lock().map_err(|e| e.to_string())?.clone(),
        dock.dock_position,
        SeasonPreset::builtins(),
    ))
}

#[tauri::command]
fn save_fx(mut settings: DriftDockSettings) -> Result<(), String> {
    let mut current = SETTINGS.lock().map_err(|e| e.to_string())?;
    settings.revision = current.revision.wrapping_add(1);
    driftdock_ipc::save_settings(&settings).map_err(|e| e.to_string())?;
    weather::set_enabled(settings.weather_sync);
    *current = settings;
    Ok(())
}

#[tauri::command]
fn place_dock(app: AppHandle, position: DockPosition) -> Result<(), String> {
    muelle_config::update(&muelle_config::default_path(), |old| {
        let mut cfg = old.unwrap_or_default();
        cfg.dock_position = position;
        Ok(cfg)
    })
    .map_err(|e| e.to_string())?;
    app.run_on_main_thread(move || unsafe { dd_side(side(position)) })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_release_notes(tag: String) -> Result<(), String> {
    let url = super::releases::page(&tag).ok_or("Invalid release tag")?;
    std::process::Command::new("/usr/bin/open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .manage(weather_cities::CitySearch::default())
        .invoke_handler(tauri::generate_handler![
            weather_cities::search_weather_cities,
            weather::set_weather_city,
            weather::weather_status,
            preferences,
            save_fx,
            place_dock,
            super::check_update,
            super::update_shown,
            open_release_notes
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let _ = APP.set(app.handle().clone());
            let cfg =
                muelle_config::load_at_startup(&muelle_config::default_path())?.unwrap_or_default();
            weather::configure(
                SETTINGS.lock().is_ok_and(|s| s.weather_sync),
                cfg.selected_weather_city().cloned(),
            );
            if !unsafe { dd_start(side(cfg.dock_position)) } {
                return Err("DriftDock host initialization failed".into());
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("DriftDock application");
}

#[unsafe(no_mangle)]
extern "C" fn dd_settings() {
    if let Some(app) = APP.get() {
        show(app)
    }
}

#[unsafe(no_mangle)]
extern "C" fn dd_quit() {
    if let Some(app) = APP.get() {
        app.exit(0)
    }
}

#[unsafe(no_mangle)]
extern "C" fn dd_enabled(primary: bool) -> bool {
    SETTINGS
        .lock()
        .is_ok_and(|s| s.fx_enabled && (primary || !s.primary_monitor_only))
}

#[unsafe(no_mangle)]
extern "C" fn dd_shader(len: &mut usize) -> *const u8 {
    *len = metal::SHADER.len();
    metal::SHADER.as_ptr()
}
#[unsafe(no_mangle)]
extern "C" fn dd_atlas(index: usize, w: &mut u32, h: &mut u32) -> *const u8 {
    let Some(&(data, height, _)) = metal::ATLASES.get(index) else {
        return std::ptr::null();
    };
    *h = height;
    *w = data.len() as u32 / (4 * height);
    data.as_ptr()
}

#[unsafe(no_mangle)]
extern "C" fn dd_create(width: f32, height: f32, seed: u64) -> *mut c_void {
    Box::into_raw(Box::new(Scene::new(width, height, seed))).cast()
}
// A serial utility queue computes the map. Only the main thread touches Scene.
// AppKit owns the returned map until its memory-cache entry is released.
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_depth_read(w: usize, h: usize, rgbx: *const u8, len: usize) -> *mut c_void {
    if rgbx.is_null() || len > 48_000_000 {
        return std::ptr::null_mut();
    }
    let pixels = unsafe { std::slice::from_raw_parts(rgbx, len) };
    metal::read_wallpaper(w, h, pixels).map_or(std::ptr::null_mut(), |map| {
        Box::into_raw(Box::new(map)).cast()
    })
}
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_depth_free(map: *mut c_void) {
    if !map.is_null() {
        unsafe { drop(Box::from_raw(map.cast::<metal::Wallpaper>())) }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_depth_apply(scene: *mut c_void, map: *const c_void) {
    if let Some(scene) = unsafe { scene.cast::<Scene>().as_mut() } {
        scene.set_wallpaper(unsafe { map.cast::<metal::Wallpaper>().as_ref() });
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_foreground(scene: *mut c_void, frames: *const [f32; 4], count: usize) {
    if frames.is_null() || count > 256 {
        return;
    }
    if let Some(scene) = unsafe { scene.cast::<Scene>().as_mut() } {
        scene.foreground(unsafe { std::slice::from_raw_parts(frames, count) });
    }
}

// Each DDDisplay owns one scene. Destruction follows display removal, on the main thread.
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_destroy(scene: *mut c_void) {
    if !scene.is_null() {
        unsafe { drop(Box::from_raw(scene.cast::<Scene>())) }
    }
}

#[repr(C)]
struct Inputs {
    w: f32,
    h: f32,
    start: f32,
    end: f32,
    top: f32,
    dt: f32,
    x: f32,
    y: f32,
    side: i32,
    clicked: u32,
    hour: u32,
    month: u32,
    now: u64,
    top_inset: f32,
    music: u32,
}

// Borrowed until the next draw or display teardown. Host copies to MTLBuffer immediately.
#[unsafe(no_mangle)]
unsafe extern "C" fn dd_frame(scene: *mut c_void, p: &Inputs, count: &mut usize) -> *const Quad {
    *count = 0;
    let Ok(mut dd) = SETTINGS.lock() else {
        return std::ptr::null();
    };
    if dd.auto_season {
        let season = driftdock_ipc::calendar_season_id(p.month);
        if season != dd.active_season
            && let Some(preset) = SeasonPreset::builtin_by_id(season)
        {
            dd.active_season = season.into();
            dd.active = preset;
            dd.revision = dd.revision.wrapping_add(1);
        }
    }
    let scene = unsafe { &mut *scene.cast::<Scene>() };
    let frame = Frame {
        size: [p.w, p.h],
        zone: DockZone {
            left: p.start,
            right: p.end,
            top: p.top,
        },
        side: p.side as i8,
        dt: p.dt.clamp(0.001, 0.05),
        pointer: (p.x, p.y),
        clicked: p.clicked != 0,
        hour: p.hour,
        now: p.now,
        month: p.month,
        top_inset: p.top_inset,
        weather: weather::current(),
        music: p.music != 0,
    };
    let quads = scene.draw(frame, &dd);
    *count = quads.len();
    quads.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculator_bridge_bounds_output() {
        let mut bytes = [0u8; 16];
        unsafe {
            assert!(dd_calculate(
                c"15% of 80".as_ptr(),
                bytes.as_mut_ptr(),
                bytes.len()
            ));
            assert_eq!(&bytes[..3], b"12\0");
            assert!(!dd_calculate(c"30*12".as_ptr(), bytes.as_mut_ptr(), 3));
            assert!(!dd_calculate(
                c"Finder".as_ptr(),
                bytes.as_mut_ptr(),
                bytes.len()
            ));
        }
    }

    #[test]
    fn native_layout_and_paths() {
        assert_eq!(size_of::<Inputs>(), 64);
        assert_eq!(std::mem::offset_of!(Inputs, music), 60);
        assert_eq!(size_of::<Quad>(), 48);
        assert_eq!(
            muelle_config::default_path().parent(),
            Some(driftdock_ipc::config_dir().as_path())
        );
    }

    #[test]
    #[ignore = "requires a Metal device and decompressed reference frames"]
    fn metal_against_d3d11() {
        use std::io::Read;
        let path = std::env::var("DRIFTDOCK_REFERENCE").expect("decompressed D3D11 reference");
        let mut source = std::fs::File::open(path).unwrap();
        let mut pixels = vec![0u8; 800 * 480 * 4];
        let mut expected = pixels.clone();
        let mut total = 0;
        for &actor in &driftdock_ipc::CHARACTERS[1..] {
            for i in 0..11 {
                let commands = metal::reference(actor, i);
                let result =
                    unsafe { dd_compare(commands.as_ptr(), commands.len(), pixels.as_mut_ptr()) };
                assert_eq!(result, 1, "Metal render failed");
                source.read_exact(&mut expected).unwrap();
                let mut foreground = 0;
                let mut error = 0u64;
                for (a, b) in pixels.chunks_exact(4).zip(expected.chunks_exact(4)) {
                    if a[3].max(b[3]) > 3 {
                        foreground += 1;
                        error += a
                            .iter()
                            .zip(b)
                            .map(|(x, y)| x.abs_diff(*y) as u64)
                            .sum::<u64>();
                    }
                }
                let mae = error as f64 / (4 * foreground) as f64;
                println!("{actor:?} {i} foreground MAE {mae:.3}");
                assert!(
                    pixels.iter().any(|&v| v > 0) && mae < 12.,
                    "{actor:?} {i}: {mae}"
                );
                total += 1;
            }
        }
        assert_eq!(total, 88);
        // D3D11 WARP fixtures use a 96-point square, neutral lighting and t=0.
        let mut source = std::fs::File::open(std::env::var("DRIFTDOCK_EFFECTS").unwrap()).unwrap();
        let mut rgba = vec![0; 96 * 96 * 4];
        for (name, style, span, ground) in [
            ("aura", 16., [0.65, 0.5], 7.),
            ("roll", 17., [7., 0.], 0.5),
            ("pop", 17., [-7., 1.], 1.),
            ("garland", 14., [1., 1.], 0.),
            ("aurora", 15., [0.13, 0.], 0.),
            ("fireflies", 15., [0.18, 3.], 0.),
        ] {
            source.read_exact(&mut rgba).unwrap();
            let quad = Quad {
                rect: [48., 384., 96., 96.],
                paint: [0., 1., style, 0.],
                params: [span[0], span[1], ground, 0.],
            };
            assert_eq!(unsafe { dd_compare(&quad, 1, pixels.as_mut_ptr()) }, 1);
            let (mut count, mut error, mut intersection, mut union) = (0, 0u64, 0u64, 0u64);
            for (i, p) in rgba.chunks_exact(4).enumerate() {
                let j = ((i / 96) * 800 + i % 96) * 4;
                let b = &pixels[j..j + 4];
                intersection += p[3].min(b[3]) as u64;
                union += p[3].max(b[3]) as u64;
                if p[3].max(b[3]) > 3 {
                    count += 4;
                    for k in 0..4 {
                        error += p[k].abs_diff(b[[2, 1, 0, 3][k]]) as u64;
                    }
                }
            }
            let mae = error as f64 / count as f64;
            let iou = intersection as f64 / union as f64;
            println!("{name}: MAE {mae:.3}, alpha IoU {iou:.4}");
            assert!(mae < 12. && iou > 0.90, "{name}");
        }
    }
}
