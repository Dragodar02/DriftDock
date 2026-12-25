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
#[cfg(test)]
mod metal;
mod screen;
mod seasonal_mascot;
mod snow;
mod store;
mod tracker;
mod update;
#[cfg_attr(not(feature = "depth-ai"), allow(dead_code))]
mod wallpaper;
mod welcome;
mod watchdog;

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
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
    let recovery = arguments.iter().skip(1).find_map(|arg| arg.strip_prefix("--fx-recovery=")?.parse::<u8>().ok());
    let mutex = if smoke_seconds().is_some() { w!("Local\\DriftDockFxSmoke") } else { w!("Local\\DriftDockFx") };
    // Keep ownership for the rest of the process lifetime.
    let Some(_instance) = acquire_instance(mutex, recovery.is_some(), 15_000) else {
        if recovery.is_none() && let Some(link) = link {
            app::hand_over(&link);
        }
        return;
    };
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    if smoke_seconds().is_none() {
        watchdog::start(recovery.unwrap_or(0), recovery.is_some() && arguments.iter().any(|arg| arg == "--fx-recovery-paused"), true);
    }
    driftdock_fx::language::choose();
    log::start();
    std::panic::set_hook(Box::new(|info| log!("panic on the {} thread: {info}", std::thread::current().name().unwrap_or("unnamed"))));
    log!("DriftDock FX {}", env!("CARGO_PKG_VERSION"));
    if let Some(attempt) = recovery {
        log!("FX recovered after a stalled renderer (attempt {attempt})");
    }
    if let Err(error) = app::run(link) {
        log!("failed: {error}");
    }
}

/// A normal second launch exits immediately. A recovery may start before its
/// predecessor has exited, so it waits for the owned mutex, including abandonment.
fn acquire_instance(name: windows::core::PCWSTR, recovering: bool, timeout_ms: u32) -> Option<windows::Win32::Foundation::HANDLE> {
    unsafe {
        let instance = CreateMutexW(None, true, name).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if recovering {
                let status = WaitForSingleObject(instance, timeout_ms);
                if status == WAIT_OBJECT_0 || status == WAIT_ABANDONED {
                    return Some(instance);
                }
            }
            let _ = CloseHandle(instance);
            return None;
        }
        Some(instance)
    }
}

#[cfg(test)]
mod singleton_tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use windows::Win32::System::Threading::ReleaseMutex;
    use windows::core::{HSTRING, PCWSTR};

    #[test]
    fn recovery_acquires_an_abandoned_mutex_without_allowing_normal_duplicates() {
        let name = format!("Local\\DriftDockFxRecoveryTest-{}", std::process::id());
        let owner_name = name.clone();
        let (ready, owned) = channel();
        let (finish, exit) = channel();
        let owner = std::thread::spawn(move || {
            let name = HSTRING::from(owner_name);
            let lock = acquire_instance(PCWSTR(name.as_ptr()), false, 0).unwrap();
            ready.send(lock.0 as isize).unwrap();
            exit.recv_timeout(Duration::from_secs(3)).unwrap();
            // The owner thread exits without releasing the mutex, exactly as if
            // Windows terminated the stalled instance.
        });
        let old_handle = owned.recv_timeout(Duration::from_secs(3)).unwrap();
        let name = HSTRING::from(name);
        let name = PCWSTR(name.as_ptr());
        assert!(acquire_instance(name, false, 0).is_none());
        assert!(acquire_instance(name, true, 10).is_none());
        finish.send(()).unwrap();
        owner.join().unwrap();
        let recovered = acquire_instance(name, true, 1_000).unwrap();
        assert!(acquire_instance(name, false, 0).is_none());
        unsafe {
            ReleaseMutex(recovered).unwrap();
            CloseHandle(recovered).unwrap();
            CloseHandle(windows::Win32::Foundation::HANDLE(old_handle as _)).unwrap();
        }
    }
}