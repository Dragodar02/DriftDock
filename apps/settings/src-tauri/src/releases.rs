//! Public release metadata only. Never follow a server-supplied link or fetch an asset.
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const LATEST: &str = "https://api.github.com/repos/Dragodar02/DriftDock/releases/latest";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const DAY: u64 = 86_400;
const LIMIT: u64 = 512 * 1024;

#[derive(Default, Deserialize, Serialize)]
struct Cache {
    attempted: Option<u64>,
    tag: Option<String>,
    shown: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

#[derive(Debug, Serialize)]
pub struct Notice {
    tag: String,
    version: String,
    announce: bool,
}

fn stable(tag: &str) -> Option<Version> {
    let v = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
    v.pre.is_empty().then_some(v)
}

pub fn page(tag: &str) -> Option<String> {
    stable(tag)?;
    Some(format!(
        "https://github.com/Dragodar02/DriftDock/releases/tag/{tag}"
    ))
}

fn newer(tag: &str, current: &str) -> Option<String> {
    let v = stable(tag)?;
    v.cmp_precedence(&Version::parse(current).ok()?)
        .is_gt()
        .then(|| v.to_string())
}

fn parse(body: &[u8]) -> Result<Option<String>, ()> {
    let r: Release = serde_json::from_slice(body).map_err(|_| ())?;
    Ok((!r.draft && !r.prerelease && stable(&r.tag_name).is_some()).then_some(r.tag_name))
}

fn fetch(endpoint: &str) -> Result<Option<String>, ()> {
    let response = reqwest::blocking::Client::builder()
        .user_agent(format!("DriftDock/{CURRENT}"))
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .build()
        .map_err(|_| ())?
        .get(endpoint)
        .send()
        .map_err(|_| ())?;
    match response.status().as_u16() {
        404 => return Ok(None),
        200 => {}
        _ => return Err(()),
    }
    let mut body = Vec::new();
    response
        .take(LIMIT + 1)
        .read_to_end(&mut body)
        .map_err(|_| ())?;
    if body.len() as u64 > LIMIT {
        return Err(());
    }
    parse(&body)
}

#[cfg(target_os = "macos")]
fn path() -> Option<PathBuf> {
    Some(driftdock_ipc::config_dir().join("releases.json"))
}

#[cfg(not(target_os = "macos"))]
fn path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("DriftDock/releases.json"))
}

// Serialize background, window and simultaneous launches. Only worker threads wait.
fn locked(path: &Path) -> Option<(File, Cache)> {
    fs::create_dir_all(path.parent()?).ok()?;
    let guard = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .ok()?;
    guard.lock().ok()?;
    let state = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Cache::default(),
        Err(_) => return None,
    };
    Some((guard, state))
}

fn save(path: &Path, state: &Cache) -> Option<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(state).ok()?).ok()?;
    fs::rename(tmp, path).ok()
}

fn refresh(
    path: &Path,
    enabled: bool,
    now: u64,
    get: impl FnOnce() -> Result<Option<String>, ()>,
) -> Option<Notice> {
    if !enabled {
        return None;
    }
    let (_guard, mut state) = locked(path)?;
    if state.attempted.is_none_or(|t| now.saturating_sub(t) >= DAY) {
        // Reserve the daily attempt before I/O, including timeouts and crashes.
        state.attempted = Some(now);
        save(path, &state)?;
        if let Ok(tag) = get() {
            state.tag = tag;
            save(path, &state)?;
        }
    }
    let tag = state.tag?;
    let version = newer(&tag, CURRENT)?;
    Some(Notice {
        announce: state.shown.as_ref() != Some(&version),
        tag,
        version,
    })
}

pub fn check() -> Option<Notice> {
    let enabled = muelle_config::load(&muelle_config::default_path())
        .ok()?
        .unwrap_or_default()
        .check_updates;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    refresh(&path()?, enabled, now, || fetch(LATEST))
}

fn mark(path: &Path, version: &str) -> Option<()> {
    let (_guard, mut state) = locked(path)?;
    if newer(state.tag.as_deref()?, CURRENT)?.as_str() == version {
        state.shown = Some(version.to_owned());
        save(path, &state)?;
    }
    Some(())
}

pub fn acknowledge(version: &str) {
    if let Some(path) = path() {
        let _ = mark(&path, version);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, net::TcpListener};

    #[test]
    fn stable_tags_only() {
        assert!(newer("v1.10.0", "1.9.0").is_some());
        assert!(newer("1.4.1", "1.4.0").is_some());
        for tag in [
            "v1.4.0+build",
            "1.3.8",
            "2.0.0-beta.1",
            "01.4.1",
            "v2.0.0/../x",
        ] {
            assert!(newer(tag, "1.4.0").is_none());
        }
        assert!(page("v1.5.0?redirect=other").is_none());
        for fixture in [
            br#"{"draft":true,"prerelease":false,"tag_name":"v9.0.0"}"#.as_slice(),
            br#"{"draft":false,"prerelease":true,"tag_name":"v9.0.0"}"#,
            br#"{"draft":false,"prerelease":false,"tag_name":"v9.0.0-rc.2"}"#,
        ] {
            assert_eq!(parse(fixture), Ok(None));
        }
        assert!(parse(b"{}").is_err());
        assert!(parse(b"not-json").is_err());
    }

    #[test]
    fn disabled_daily_errors_restarts_and_seen_version() {
        let path = std::env::temp_dir().join(format!(
            "drift-release-{}-{:?}/cache.json",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let no_call = || panic!("unexpected HTTP");
        assert!(refresh(&path, false, 1, no_call).is_none());
        assert!(!path.exists());
        assert!(refresh(&path, true, 1, || Err(())).is_none());
        assert!(refresh(&path, true, DAY, no_call).is_none());
        assert!(
            refresh(&path, true, DAY + 1, || Ok(Some("v99.1.0".into())))
                .is_some_and(|n| n.announce)
        );
        assert!(mark(&path, "99.1.0").is_some());
        assert!(refresh(&path, true, DAY + 2, no_call).is_some_and(|n| !n.announce));
        assert!(refresh(&path, false, 3 * DAY, no_call).is_none());
        assert!(
            refresh(&path, true, 3 * DAY, || Ok(Some("99.2.0".into()))).is_some_and(|n| n.announce)
        );
    }

    #[test]
    fn loopback_release_api() -> Result<(), Box<dyn std::error::Error>> {
        for status in [200, 404, 403, 500, 302] {
            let server = TcpListener::bind("127.0.0.1:0")?;
            let url = format!("http://{}/latest", server.local_addr()?);
            let handle = std::thread::spawn(move || -> std::io::Result<()> {
                let (mut client, _) = server.accept()?;
                let mut bytes = Vec::new();
                for b in std::io::BufReader::new(&client).bytes() {
                    bytes.push(b?);
                    if bytes.ends_with(b"\r\n\r\n") {
                        break;
                    }
                }
                let request = String::from_utf8_lossy(&bytes).to_lowercase();
                assert!(request.starts_with("get /latest http/1.1"));
                assert!(request.contains(&format!("user-agent: driftdock/{CURRENT}")));
                assert!(!request.contains("authorization:") && !request.contains("cookie:"));
                let body = r#"{"draft":false,"prerelease":false,"tag_name":"v1.10.0","html_url":"https://example.invalid"}"#;
                write!(
                    client,
                    "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            });
            let result = fetch(&url);
            handle.join().map_err(|_| "mock server panicked")??;
            match status {
                200 => assert_eq!(result, Ok(Some("v1.10.0".into()))),
                404 => assert_eq!(result, Ok(None)),
                _ => assert!(result.is_err()),
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "one explicit public GitHub request"]
    fn public_release_probe() -> Result<(), ()> {
        let tag = fetch(LATEST)?;
        println!(
            "latest stable tag: {tag:?}, newer: {:?}",
            tag.as_deref().and_then(|t| newer(t, CURRENT))
        );
        Ok(())
    }
}
