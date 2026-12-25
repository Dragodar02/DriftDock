#[cfg(windows)]
pub mod card;
#[cfg(windows)]
pub mod install;
#[cfg(windows)]
pub mod language;

// macOS hosts the same simulation and motion planner inside the Tauri process.
#[cfg(target_os = "macos")]
pub mod santa;
#[cfg(target_os = "macos")]
pub mod seasonal_mascot;
#[cfg(target_os = "macos")]
pub mod metal;
