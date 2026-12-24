//! Opt-in Windows process-level recovery probe; never packaged with DriftDock.
//! Set DRIFTDOCK_FX_PROBE_ID to a unique number and DRIFTDOCK_FX_PROBE_MARKER
//! to a new temporary file, then run this example. The stalled parent should
//! exit with code 1 after ~90s; the one successor should write the marker.
#[allow(dead_code)]
#[path = "../src/watchdog.rs"]
mod watchdog;

use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::core::{HSTRING, PCWSTR};

fn main() {
    let id: u64 = std::env::var("DRIFTDOCK_FX_PROBE_ID").expect("set a unique probe ID").parse().unwrap();
    let marker = std::env::var_os("DRIFTDOCK_FX_PROBE_MARKER").expect("set a temporary marker file");
    let recovery = std::env::args().skip(1).find_map(|arg| arg.strip_prefix("--fx-recovery=")?.parse::<u8>().ok());
    let name = HSTRING::from(format!("Local\\DriftDockFxRecoveryProbe-{id}"));
    let instance = unsafe { CreateMutexW(None, true, PCWSTR(name.as_ptr())).unwrap() };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        assert!(recovery.is_some());
        let status = unsafe { WaitForSingleObject(instance, 15_000) };
        assert!(status == WAIT_OBJECT_0 || status == WAIT_ABANDONED);
    }

    if let Some(attempt) = recovery {
        assert_eq!(attempt, 1);
        assert!(std::env::args().any(|arg| arg == "--fx-recovery-paused"));
        std::fs::write(marker, format!("recovered attempt={attempt} paused=true pid={}", std::process::id())).unwrap();
        unsafe {
            ReleaseMutex(instance).unwrap();
            CloseHandle(instance).unwrap();
        }
        return;
    }

    watchdog::start(0, true, false);
    // Deliberately never pulse; the real watchdog must launch the example again
    // and terminate this process. No windows, user settings or real FX mutex.
    std::thread::sleep(Duration::from_secs(120));
    panic!("watchdog did not recover the stalled process");
}
