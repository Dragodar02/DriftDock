//! Keep FX recoverable when a driver or startup call stops making progress.
//! A healthy loop pulses even while deliberately paused. Do not rely on FPS.
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(5);
const STALL: Duration = Duration::from_secs(90);
const MAX_POLL_GAP: Duration = Duration::from_secs(15);
const HEALTHY_RESET: Duration = Duration::from_secs(300);
const MAX_RECOVERIES: u8 = 3;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static PROGRESS: AtomicU64 = AtomicU64::new(0);
static STOPPING: AtomicBool = AtomicBool::new(false);
static MANUAL_PAUSED: AtomicBool = AtomicBool::new(false);

#[derive(Debug)]
struct Health {
    last_progress: u64,
    idle: Duration,
    healthy: Duration,
    attempts: u8,
}

impl Health {
    fn new(progress: u64, attempts: u8) -> Self {
        Self { last_progress: progress, idle: Duration::ZERO, healthy: Duration::ZERO, attempts }
    }

    /// Ignore long scheduler/suspend gaps rather than treating a sleeping PC as hung.
    fn observe(&mut self, elapsed: Duration, progress: u64) -> bool {
        if elapsed > MAX_POLL_GAP {
            self.last_progress = progress;
            self.idle = Duration::ZERO;
            self.healthy = Duration::ZERO;
            return false;
        }
        if progress != self.last_progress {
            self.last_progress = progress;
            self.idle = Duration::ZERO;
            self.healthy += elapsed;
            if self.healthy >= HEALTHY_RESET {
                self.attempts = 0;
            }
        } else {
            self.healthy = Duration::ZERO;
            self.idle += elapsed;
        }
        self.idle >= STALL
    }

    fn next_attempt(&self) -> Option<u8> {
        (self.attempts < MAX_RECOVERIES).then(|| self.attempts + 1)
    }
}

/// In a stalled process ordinary Windows shutdown can itself wait on a lock
/// held by a blocked thread. The watchdog only terminates its own FX process;
/// the replacement waits for the singleton mutex before it starts.
fn terminate_stalled(exit_code: u32) -> ! {
    use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
    unsafe {
        let _ = TerminateProcess(GetCurrentProcess(), exit_code);
    }
    std::process::exit(exit_code as i32)
}

pub fn progress() {
    PROGRESS.fetch_add(1, Ordering::Relaxed);
}

pub fn stop() {
    STOPPING.store(true, Ordering::Release);
}

pub fn manual_pause(paused: bool) {
    MANUAL_PAUSED.store(paused, Ordering::Relaxed);
}

pub fn initially_paused() -> bool {
    MANUAL_PAUSED.load(Ordering::Relaxed)
}

/// Start before loading preferences or initializing D3D, so startup stalls are covered too.
/// A recovered instance waits for the old singleton mutex to be released before starting.
pub fn start(attempts: u8, paused: bool, follow_dock: bool) {
    manual_pause(paused);
    progress();
    let _ = std::thread::Builder::new().name("fx-health".into()).spawn(move || {
        let mut health = Health::new(PROGRESS.load(Ordering::Relaxed), attempts);
        let mut checked = Instant::now();
        let mut dock = None;
        loop {
            std::thread::sleep(INTERVAL);
            // The dock can request a clean shutdown even when the renderer is
            // blocked and cannot read the bridge itself. Do not resurrect it.
            if follow_dock {
                if dock.is_none() {
                    dock = driftdock_ipc::BridgeReader::open();
                }
                if dock.as_ref().and_then(driftdock_ipc::BridgeReader::read).is_some_and(|snapshot| snapshot.request_quit != 0) {
                    stop();
                }
            }
            let now = Instant::now();
            let hung = health.observe(now.duration_since(checked), PROGRESS.load(Ordering::Relaxed));
            checked = now;
            if !hung {
                continue;
            }

            // Do not restart after a deliberate exit. A blocked shutdown may still
            // terminate the old process, but must never resurrect it.
            if STOPPING.load(Ordering::Acquire) {
                terminate_stalled(0);
            }
            let Some(attempt) = health.next_attempt() else {
                // Three consecutive failures without a healthy period: avoid a
                // restart storm on a permanently incompatible GPU or setup.
                terminate_stalled(1);
            };

            let Ok(exe) = std::env::current_exe() else { return };
            let mut successor = Command::new(exe);
            successor.arg(format!("--fx-recovery={attempt}")).creation_flags(CREATE_NO_WINDOW);
            if initially_paused() {
                successor.arg("--fx-recovery-paused");
            }
            // Avoid using the regular logger here; its mutex or disk write may
            // itself be the operation that has stalled.
            if STOPPING.load(Ordering::Acquire) {
                terminate_stalled(0);
            }
            // The renderer might have recovered during our check.
            if PROGRESS.load(Ordering::Relaxed) != health.last_progress {
                continue;
            }
            if let Ok(mut child) = successor.spawn() {
                if STOPPING.load(Ordering::Acquire) {
                    let _ = child.kill();
                    terminate_stalled(0);
                }
                terminate_stalled(1);
            }
            // If Windows couldn't launch the installed executable, retry later,
            // not in a tight loop.
            health.idle = Duration::ZERO;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stalls_only_after_ninety_seconds_without_progress() {
        let mut health = Health::new(0, 0);
        for _ in 0..17 {
            assert!(!health.observe(INTERVAL, 0));
        }
        assert!(health.observe(INTERVAL, 0));
        assert_eq!(health.next_attempt(), Some(1));
    }

    #[test]
    fn paused_but_responsive_loop_never_recovers() {
        let mut health = Health::new(0, 0);
        for progress in 1..=100 {
            assert!(!health.observe(INTERVAL, progress));
        }
    }

    #[test]
    fn machine_suspend_does_not_count_as_a_stall() {
        let mut health = Health::new(0, 0);
        for _ in 0..17 {
            assert!(!health.observe(INTERVAL, 0));
        }
        assert!(!health.observe(Duration::from_secs(3600), 0));
        assert!(!health.observe(INTERVAL, 0));
    }

    #[test]
    fn limits_repeated_restarts_and_recovers_budget_after_healthy_runtime() {
        let mut health = Health::new(0, MAX_RECOVERIES);
        assert_eq!(health.next_attempt(), None);
        for progress in 1..=60 {
            assert!(!health.observe(INTERVAL, progress));
        }
        assert_eq!(health.next_attempt(), Some(1));
    }
}
