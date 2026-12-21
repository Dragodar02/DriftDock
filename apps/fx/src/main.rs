#![windows_subsystem = "windows"]

mod app;
mod autopilot;
mod clicks;
mod desktop;
mod fight;
mod fonts;
mod halloween;
mod light;
mod log;
mod menu;
mod new_year;
mod picture;
mod prefs;
mod render;
mod santa;
mod screen;
mod seasonal_mascot;
mod snow;
mod store;
mod tracker;
mod update;
#[cfg_attr(not(feature = "depth-ai"), allow(dead_code))]
mod wallpaper;
mod welcome;

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::core::w;

/// Bounded local runs use the normal renderer and shut down through WM_CLOSE.
fn smoke_seconds() -> Option<u32> {
    static SECONDS: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *SECONDS.get_or_init(|| {
        std::env::args().skip(1).find_map(|arg| arg.strip_prefix("--smoke-seconds=")?.parse::<u32>().ok())
            .filter(|s| (3..=1800).contains(s))
    })
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.get(1).map(String::as_str)==Some("--test-season-frames") {
        std::process::exit(i32::from(render::skill_probe::run().is_err()));
    }
    if arguments.get(1).map(String::as_str) == Some(wallpaper::READ) {
        std::process::exit(wallpaper::read_for_another_run(&arguments[2..]));
    }
    // What "Uninstall" in Settings runs; it removes everything, even with Snowhush still running.
    if std::env::args().skip(1).any(|argument| argument == "--uninstall") {
        driftdock_fx::install::uninstall();
        return;
    }
    let link = arguments.iter().skip(1).find(|argument| argument.starts_with("snowhush://")).cloned();
    unsafe {
        let mutex = if smoke_seconds().is_some() { w!("Local\\DriftDockFxSmoke") } else { w!("Local\\DriftDockFx") };
        let _instance = CreateMutexW(None, true, mutex);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Some(link) = link {
                app::hand_over(&link);
            }
            return;
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    driftdock_fx::language::choose();
    log::start();
    std::panic::set_hook(Box::new(|info| log!("panic on the {} thread: {info}", std::thread::current().name().unwrap_or("unnamed"))));
    log!("DriftDock FX {}", env!("CARGO_PKG_VERSION"));
    if let Err(error) = app::run(link) {
        log!("failed: {error}");
    }
}
