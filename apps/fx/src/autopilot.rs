//! Built-in Game & 3D Render Auto-Pause monitor for DriftDock FX.
//!
//! Checks running processes via `CreateToolhelp32Snapshot` and exclusive D3D fullscreen
//! via `SHQueryUserNotificationState`. Zero global hooks, zero admin privileges, zero
//! hardcoded install paths, and completely safe alongside anti-cheat (FACEIT/Vanguard).

use std::collections::HashSet;
use std::time::{Duration, Instant};

use driftdock_ipc::AutopilotConfig;

#[cfg(windows)]
use windows::Win32::Foundation::CloseHandle;
#[cfg(windows)]
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
#[cfg(windows)]
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const EXIT_GRACE: Duration = Duration::from_secs(3);

pub struct Autopilot {
    cfg: AutopilotConfig,
    game_set: HashSet<String>,
    render_set: HashSet<String>,
    last_poll: Option<Instant>,
    paused: bool,
    reason: Option<String>,
    clear_since: Option<Instant>,
}

impl Autopilot {
    pub fn new(cfg: AutopilotConfig) -> Self {
        let mut ap = Self {
            cfg: AutopilotConfig::default(),
            game_set: HashSet::new(),
            render_set: HashSet::new(),
            last_poll: None,
            paused: false,
            reason: None,
            clear_since: None,
        };
        ap.update_config(cfg);
        ap
    }

    pub fn update_config(&mut self, cfg: AutopilotConfig) {
        self.game_set = cfg.games.iter().map(|s| normalize_proc(s)).filter(|s| !s.is_empty()).collect();
        self.render_set = cfg.render_apps.iter().map(|s| normalize_proc(s)).filter(|s| !s.is_empty()).collect();
        self.cfg = cfg;
        if !self.cfg.enabled {
            self.paused = false;
            self.reason = None;
            self.clear_since = None;
        }
        self.last_poll = None;
    }

    /// Periodically checks whether a game, fullscreen D3D app, or 3D/render app is running.
    /// Returns `Some(paused)` when pause state transitions.
    pub fn poll(&mut self) -> Option<(bool, String)> {
        if !self.cfg.enabled {
            return None;
        }
        let now = Instant::now();
        if self.last_poll.is_some_and(|t| now.duration_since(t) < POLL_INTERVAL) {
            return None;
        }
        self.last_poll = Some(now);

        self.transition(now, self.detect_trigger())
    }

    fn transition(&mut self, now: Instant, hit: Option<String>) -> Option<(bool, String)> {
        match hit {
            Some(why) => {
                self.clear_since = None;
                if !self.paused {
                    self.paused = true;
                    self.reason = Some(why.clone());
                    return Some((true, why));
                }
            }
            None => {
                if self.paused {
                    match self.clear_since {
                        None => self.clear_since = Some(now),
                        Some(since) if now.duration_since(since) >= EXIT_GRACE => {
                            self.paused = false;
                            self.clear_since = None;
                            let prev = self.reason.take().unwrap_or_else(|| "idle".into());
                            return Some((false, prev));
                        }
                        _ => {}
                    }
                }
            }
        }
        None
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    fn detect_trigger(&self) -> Option<String> {
        #[cfg(windows)]
        {
            if self.cfg.pause_on_d3d_fullscreen
                && let Ok(state) = unsafe { SHQueryUserNotificationState() }
                && state == QUNS_RUNNING_D3D_FULL_SCREEN
            {
                return Some("D3D fullscreen".into());
            }
            if !self.cfg.pause_in_games && !self.cfg.pause_in_3d_apps {
                return None;
            }
            let procs = running_process_names();
            if self.cfg.pause_in_games {
                for p in &procs {
                    if self.game_set.contains(p) {
                        return Some(format!("game:{p}"));
                    }
                }
            }
            if self.cfg.pause_in_3d_apps {
                for p in &procs {
                    if self.render_set.contains(p) {
                        return Some(format!("3d:{p}"));
                    }
                }
            }
        }
        None
    }
}

fn normalize_proc(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    trimmed.strip_suffix(".exe").unwrap_or(&trimmed).to_string()
}

#[cfg(windows)]
fn running_process_names() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                let norm = normalize_proc(&name);
                if !norm.is_empty() {
                    out.push(norm);
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_process_names_case_and_exe_suffix() {
        assert_eq!(normalize_proc("Blender.EXE"), "blender");
        assert_eq!(normalize_proc("  cs2  "), "cs2");
        assert_eq!(normalize_proc("Adobe Substance 3D Painter.exe"), "adobe substance 3d painter");
    }

    #[test]
    fn fullscreen_and_games_hold_pause_until_the_grace_period_ends() {
        let mut ap = Autopilot::new(AutopilotConfig::default());
        let start = Instant::now();
        for reason in ["D3D fullscreen", "game:demo", "3d:demo"] {
            assert!(ap.transition(start, Some(reason.into())).unwrap().0);
            assert!(ap.transition(start, None).is_none());
            assert!(ap.is_paused());
            assert!(ap.transition(start + EXIT_GRACE / 2, Some(reason.into())).is_none());
            assert!(ap.transition(start + EXIT_GRACE, None).is_none());
            assert!(!ap.transition(start + EXIT_GRACE * 2, None).unwrap().0);
            assert!(!ap.is_paused());
        }
    }

    #[test]
    fn disabled_autopilot_never_pauses() {
        let mut cfg = AutopilotConfig::default();
        cfg.enabled = false;
        let mut ap = Autopilot::new(cfg);
        assert!(ap.poll().is_none());
        assert!(!ap.is_paused());
    }
}
