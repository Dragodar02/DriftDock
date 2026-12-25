//! Safe, reversible universal Winter Glass-Gold Windows cursor scheme switcher.
//!
//! Always backs up the user's original `HKCU\Control Panel\Cursors` values into
//! `%APPDATA%\DriftDock\cursors-backup.json` before changing anything, so disabling
//! winter cursors restores the exact previous cursor scheme in one step.

#[cfg(windows)]
use std::collections::BTreeMap;
#[cfg(windows)]
use std::fs;
use std::path::{Path, PathBuf};

use crate::config_dir;

#[cfg(windows)]
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_EXPAND_SZ, REG_SZ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{SPI_SETCURSORS, SPIF_SENDCHANGE, SystemParametersInfoW};
#[cfg(windows)]
use windows::core::{PCWSTR, w};

#[cfg(windows)]
const CURSOR_MAP: &[(&str, &str)] = &[
    ("Arrow", "winter_arrow.cur"),
    ("Hand", "winter_link.cur"),
    ("IBeam", "winter_ibeam.cur"),
    ("Wait", "winter_busy.ani"),
    ("AppStarting", "winter_working.ani"),
    ("SizeAll", "winter_move.cur"),
    ("SizeNS", "winter_ns.cur"),
    ("SizeWE", "winter_ew.cur"),
    ("SizeNWSE", "winter_nwse.cur"),
    ("SizeNESW", "winter_nesw.cur"),
    ("Crosshair", "winter_cross.cur"),
    ("No", "winter_no.cur"),
    ("Help", "winter_help.cur"),
];

#[must_use]
pub fn backup_path() -> PathBuf {
    config_dir().join("cursors-backup.json")
}

/// Locates the bundled `cursors/winter` folder next to the executable or in repo assets.
#[must_use]
pub fn find_winter_cursor_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        for candidate in [
            dir.join("cursors").join("winter"),
            dir.join("assets").join("cursors").join("winter"),
            dir.join("..").join("assets").join("cursors").join("winter"),
        ] {
            if candidate.join("winter_arrow.cur").is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn read_reg_string(hkey: HKEY, name: &str) -> Option<String> {
    let wname = to_wide(name);
    let mut size = 0u32;
    let status = unsafe { RegQueryValueExW(hkey, PCWSTR(wname.as_ptr()), None, None, None, Some(&mut size)) };
    if status.is_err() || size < 2 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    let status = unsafe { RegQueryValueExW(hkey, PCWSTR(wname.as_ptr()), None, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    if status.is_err() {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

#[cfg(windows)]
fn write_reg_string(hkey: HKEY, name: &str, value: &str, expand: bool) -> std::io::Result<()> {
    let wname = to_wide(name);
    let wval = to_wide(value);
    let bytes = unsafe { std::slice::from_raw_parts(wval.as_ptr().cast::<u8>(), wval.len() * 2) };
    let kind = if expand { REG_EXPAND_SZ } else { REG_SZ };
    let status = unsafe { RegSetValueExW(hkey, PCWSTR(wname.as_ptr()), Some(0), kind, Some(bytes)) };
    if status.is_err() {
        return Err(std::io::Error::other(format!("RegSetValueExW failed for {name}")));
    }
    Ok(())
}

#[cfg(windows)]
fn refresh_system_cursors() {
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE);
    }
}

/// Applies the universal Winter Glass-Gold cursor scheme, backing up the user's current scheme first.
#[cfg(windows)]
pub fn apply_winter_cursors(cursor_dir: &Path) -> std::io::Result<()> {
    if !cursor_dir.join("winter_arrow.cur").is_file() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "winter_arrow.cur not found"));
    }

    let mut hkey = HKEY::default();
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, w!("Control Panel\\Cursors"), Some(0), KEY_READ | KEY_WRITE, &mut hkey) };
    if status.is_err() {
        return Err(std::io::Error::other("Cannot open HKCU\\Control Panel\\Cursors"));
    }

    // Back up original scheme once (never overwrite an existing original backup with winter cursors!).
    let bak = backup_path();
    if !bak.is_file() {
        let mut saved = BTreeMap::new();
        if let Some(def) = read_reg_string(hkey, "") {
            saved.insert(String::new(), def);
        }
        for &(reg_name, _) in CURSOR_MAP {
            saved.insert(reg_name.to_string(), read_reg_string(hkey, reg_name).unwrap_or_default());
        }
        if let Some(parent) = bak.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&saved) {
            let _ = fs::write(&bak, json.as_bytes());
        }
    }

    let _ = write_reg_string(hkey, "", "DriftDock Winter Glass", false);
    let scheme_src: u32 = 1;
    let wsrc = to_wide("Scheme Source");
    let _ = unsafe {
        RegSetValueExW(
            hkey,
            PCWSTR(wsrc.as_ptr()),
            Some(0),
            REG_DWORD,
            Some(&scheme_src.to_le_bytes()),
        )
    };
    for &(reg_name, file_name) in CURSOR_MAP {
        let full = cursor_dir.join(file_name);
        if full.is_file() {
            let _ = write_reg_string(hkey, reg_name, &full.to_string_lossy(), true);
        }
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    refresh_system_cursors();
    Ok(())
}

/// Restores the user's backed-up cursor scheme (or clean Windows default if no backup exists).
#[cfg(windows)]
pub fn restore_default_cursors() -> std::io::Result<()> {
    let mut hkey = HKEY::default();
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, w!("Control Panel\\Cursors"), Some(0), KEY_WRITE, &mut hkey) };
    if status.is_err() {
        return Err(std::io::Error::other("Cannot open HKCU\\Control Panel\\Cursors"));
    }

    let bak = backup_path();
    let restored = fs::read_to_string(&bak)
        .ok()
        .and_then(|txt| serde_json::from_str::<BTreeMap<String, String>>(&txt).ok());

    if let Some(map) = restored {
        for (k, v) in map {
            let _ = write_reg_string(hkey, &k, &v, !k.is_empty());
        }
    } else {
        let _ = write_reg_string(hkey, "", "", false);
        for &(reg_name, _) in CURSOR_MAP {
            let _ = write_reg_string(hkey, reg_name, "", true);
        }
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    refresh_system_cursors();
    Ok(())
}

#[cfg(not(windows))]
pub fn apply_winter_cursors(_cursor_dir: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(not(windows))]
pub fn restore_default_cursors() -> std::io::Result<()> {
    Ok(())
}
