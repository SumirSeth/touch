//! Checks GitHub for a newer release and installs it.
//!
//! The tray agent checks once a day in the background, skipping metered connections, and remembers what it found
//! in `update.json` beside the config. Settings shows it and installs it: the release's setup program is
//! downloaded, checked against the release's `SHA256SUMS.txt`, and run with `/P /R`. That shows only a progress
//! bar, closes the running Touch, installs over it and starts it again. Only the per-user installer can update
//! itself this way; other installs (the MSI, a build from source) get a link to the release instead.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows::{
    Win32::Networking::WinHttp::*,
    core::{PCWSTR, w},
};

const LATEST_URL: &str = "https://api.github.com/repos/SumirSeth/touch/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/SumirSeth/touch/releases";
/// How often the background check runs.
const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// How long after the agent starts the first check waits, so it stays out of the way while Windows signs in.
const FIRST_CHECK: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    /// The tag, such as `v0.2.0`.
    pub tag: String,
    /// The release page.
    pub page: String,
    assets: Vec<(String, String)>,
}

impl Release {
    /// The version without the leading `v`.
    pub fn version(&self) -> &str {
        self.tag.trim_start_matches('v')
    }
    fn setup_name(&self) -> String {
        format!("touch_{}_x64-setup.exe", self.version())
    }
    fn asset_url(&self, name: &str) -> Result<&str, String> {
        self.assets
            .iter()
            .find(|(asset, _)| asset == name)
            .map(|(_, url)| url.as_str())
            .ok_or_else(|| {
                format!(
                    "Release {} has no file named {name}. Download it from {}.",
                    self.tag, self.page
                )
            })
    }
}

/// What the last check found, saved as `update.json` next to the config.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Whether the agent checks by itself.
    pub check: bool,
    /// The newest version found, or empty when Touch is up to date.
    pub version: String,
    /// That version's release page.
    pub page: String,
    /// When the last check finished, in seconds since 1970.
    pub checked: u64,
}

impl State {
    fn path() -> PathBuf {
        gestures_engine::config_path().with_file_name("update.json")
    }
    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }
    fn load_from(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Self {
                check: true,
                ..Self::default()
            })
    }
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&Self::path())
    }
    fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }
    /// The newer version found by the last check, if it is still newer than this build.
    pub fn available(&self) -> Option<&str> {
        is_newer(&self.version, env!("CARGO_PKG_VERSION")).then_some(self.version.as_str())
    }
    /// Records the result of a check.
    pub fn found(&mut self, release: Option<&Release>) {
        self.version = release.map(|r| r.version().to_owned()).unwrap_or_default();
        self.page = release.map(|r| r.page.clone()).unwrap_or_default();
        self.checked = now();
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Returns the latest release if it is newer than this build.
pub fn check() -> Result<Option<Release>, String> {
    // Tests can point at a local release description; only `file://` paths are accepted.
    let body = match std::env::var("TOUCH_RELEASE_URL")
        .ok()
        .and_then(|url| url.strip_prefix("file://").map(String::from))
    {
        Some(path) => std::fs::read(path),
        None => get(LATEST_URL).map_err(std::io::Error::other),
    }
    .map_err(|e| format!("Couldn't check for updates: {e}"))?;
    let release = parse_release(&body)?;
    Ok(is_newer(release.version(), env!("CARGO_PKG_VERSION")).then_some(release))
}

/// Runs the daily check on its own thread for the life of the agent. `found` is called with each newer version.
pub fn spawn_background(found: impl Fn(&str) + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || {
            std::thread::sleep(FIRST_CHECK);
            loop {
                let mut state = State::load();
                let due = Duration::from_secs(state.checked) + INTERVAL;
                let wait = due.saturating_sub(Duration::from_secs(now()));
                if wait.is_zero() && state.check && unmetered() {
                    if let Ok(release) = check() {
                        state.found(release.as_ref());
                        let _ = state.save();
                        if let Some(version) = state.available() {
                            found(version);
                        }
                    }
                    std::thread::sleep(INTERVAL);
                } else {
                    // Look again when the next check is due, or in an hour if checks are off or the network is
                    // metered.
                    std::thread::sleep(if wait.is_zero() {
                        Duration::from_secs(60 * 60)
                    } else {
                        wait.min(INTERVAL)
                    });
                }
            }
        });
}

/// True on an unmetered connection. Unknown counts as metered.
fn unmetered() -> bool {
    use windows::Win32::{Networking::NetworkListManager::*, System::Com::*};
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return false;
        }
        let result = (|| {
            let manager: INetworkCostManager =
                CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL).ok()?;
            let mut cost = 0;
            manager.GetCost(&mut cost, std::ptr::null()).ok()?;
            Some(cost == NLM_CONNECTION_COST_UNRESTRICTED.0 as u32)
        })()
        .unwrap_or(false);
        CoUninitialize();
        result
    }
}

/// True when this executable came from the per-user setup program, which can update it in place.
pub fn self_updating() -> bool {
    static SELF_UPDATING: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SELF_UPDATING.get_or_init(installed_by_setup)
}
fn installed_by_setup() -> bool {
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    else {
        return false;
    };
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Touch")
        .and_then(|key| key.get_value::<String, _>("InstallLocation"))
        .is_ok_and(|location| Path::new(location.trim_matches('"')) == dir)
}

/// Downloads and checks the release's setup program, then starts it. The setup closes this process and the agent,
/// installs, and starts Touch again, so the caller should quit once this returns `Ok`.
pub fn install(release: &Release) -> Result<(), String> {
    let dir = std::env::temp_dir().join("Touch-update");
    let setup = download_setup(release, &dir, get)?;
    std::process::Command::new(&setup)
        .args(["/P", "/R"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't start the update: {e}"))
}

fn download_setup(
    release: &Release,
    dir: &Path,
    mut download: impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<PathBuf, String> {
    let name = release.setup_name();
    // Resolve both files before downloading either.
    let url = release.asset_url(&name)?;
    let sums = download(release.asset_url("SHA256SUMS.txt")?)?;
    let sums = String::from_utf8(sums).map_err(|e| e.to_string())?;
    let bytes = download(url)?;
    verify(&name, &bytes, &parse_sums(&sums))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't save the update: {e}"))?;
    let path = dir.join(&name);
    std::fs::write(&path, bytes).map_err(|e| format!("Couldn't save the update: {e}"))?;
    Ok(path)
}

fn verify(asset: &str, bytes: &[u8], sums: &[(&str, &str)]) -> Result<(), String> {
    let expected = sums
        .iter()
        .find(|(name, _)| *name == asset)
        .map(|(_, hash)| *hash)
        .ok_or_else(|| {
            format!("SHA256SUMS.txt has no checksum for {asset}. Nothing was changed.")
        })?;
    if !sha256_hex(bytes).eq_ignore_ascii_case(expected) {
        return Err(format!(
            "{asset} doesn't match its checksum. Nothing was changed."
        ));
    }
    Ok(())
}

fn parse_release(body: &[u8]) -> Result<Release, String> {
    let json: serde_json::Value = serde_json::from_slice(body)
        .map_err(|e| format!("Couldn't read the release from GitHub: {e}"))?;
    let text = |value: &serde_json::Value, key: &str| {
        value.get(key).and_then(|v| v.as_str()).map(str::to_owned)
    };
    let tag = text(&json, "tag_name").ok_or("The release from GitHub has no version.")?;
    let page = text(&json, "html_url").unwrap_or_else(|| RELEASES_PAGE.into());
    let assets = json
        .get("assets")
        .and_then(|assets| assets.as_array())
        .into_iter()
        .flatten()
        .filter_map(|asset| Some((text(asset, "name")?, text(asset, "browser_download_url")?)))
        .collect();
    Ok(Release { tag, page, assets })
}

/// Reads `HASH  name` lines, the format the release workflow writes.
fn parse_sums(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .filter_map(|line| {
            let (hash, name) = line.trim().split_once(char::is_whitespace)?;
            Some((name.trim().trim_start_matches('*'), hash))
        })
        .collect()
}

fn version_parts(version: &str) -> Option<Vec<u64>> {
    let version = version.trim().trim_start_matches('v');
    // Pre-releases (`0.2.0-beta`) and build metadata are never offered.
    if version.contains(['-', '+']) {
        return None;
    }
    let parts: Option<Vec<u64>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts.filter(|p| p.len() == 3)
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (version_parts(latest), version_parts(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Requests an https URL and returns the body. WinHTTP follows redirects and uses the system proxy settings.
fn get(url: &str) -> Result<Vec<u8>, String> {
    if let Some(path) = url.strip_prefix("file://") {
        // Only reachable through TOUCH_RELEASE_URL, for tests.
        if std::env::var_os("TOUCH_RELEASE_URL").is_some() {
            return std::fs::read(path).map_err(|e| e.to_string());
        }
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or("Only https downloads are allowed.")?;
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let path = if path.is_empty() { "/" } else { path };
    let (host, path) = (wide(host), wide(path));
    let fail = |step: &str| {
        format!(
            "{step} failed: {}",
            windows::core::Error::from_win32().message()
        )
    };

    struct Handle(*mut core::ffi::c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    unsafe {
        let agent = wide(format!("Touch/{}", env!("CARGO_PKG_VERSION")));
        let session = Handle(WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err(fail("Opening a connection"));
        }
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 30_000).map_err(|e| e.to_string())?;
        let connection = Handle(WinHttpConnect(
            session.0,
            PCWSTR(host.as_ptr()),
            INTERNET_DEFAULT_HTTPS_PORT,
            0,
        ));
        if connection.0.is_null() {
            return Err(fail("Connecting"));
        }
        let request = Handle(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err(fail("Creating the request"));
        }
        let headers: Vec<u16> = "Accept: application/vnd.github+json, application/octet-stream\r\n"
            .encode_utf16()
            .collect();
        WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0)
            .and_then(|()| WinHttpReceiveResponse(request.0, std::ptr::null_mut()))
            .map_err(|e| format!("The download failed: {}", e.message()))?;

        let mut status = 0u32;
        let mut size = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(|e| e.message())?;
        if status != 200 {
            return Err(format!("GitHub returned HTTP {status}."));
        }

        let mut body = Vec::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
            )
            .map_err(|e| format!("The download failed: {}", e.message()))?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read as usize]);
        }
        Ok(body)
    }
}

fn wide(value: impl AsRef<str>) -> Vec<u16> {
    value.as_ref().encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release() -> Release {
        parse_release(br#"{"tag_name":"v0.2.0","html_url":"page","assets":[{"name":"touch_0.2.0_x64-setup.exe","browser_download_url":"setup"},{"name":"SHA256SUMS.txt","browser_download_url":"sums"}]}"#).unwrap()
    }

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("touch-update-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn versions_compare_as_numbers_and_skip_pre_releases() {
        assert!(is_newer("v0.10.0", "0.9.9"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
        for bad in ["0.2.0-beta", "0.2", "0.2.0.1", "oops", ""] {
            assert!(!is_newer(bad, "0.1.0"), "{bad}");
        }
    }

    #[test]
    fn release_names_its_setup_and_requires_both_files() {
        let r = release();
        assert_eq!(r.version(), "0.2.0");
        assert_eq!(r.setup_name(), "touch_0.2.0_x64-setup.exe");
        assert_eq!(r.page, "page");
        for missing in ["setup", "sums"] {
            let mut r = release();
            r.assets.retain(|(_, url)| url != missing);
            let mut downloads = 0;
            let result = download_setup(&r, &temp("missing"), |_| {
                downloads += 1;
                Ok(vec![])
            });
            assert!(result.is_err());
            assert_eq!(downloads, 0, "nothing is downloaded when a file is missing");
        }
    }

    #[test]
    fn setup_is_saved_only_when_its_checksum_matches() {
        let bytes = b"setup bytes";
        let hash = sha256_hex(bytes);
        for (sums, ok) in [
            (format!("{hash}  touch_0.2.0_x64-setup.exe\r\n"), true),
            (
                format!("{}  touch_0.2.0_x64-setup.exe", hash.to_uppercase()),
                true,
            ),
            (format!("{hash} *touch_0.2.0_x64-setup.exe"), true),
            ("0000  touch_0.2.0_x64-setup.exe".into(), false),
            (format!("{hash}  touch_0.2.0_x64_en-US.msi"), false),
        ] {
            let dir = temp("verify");
            let result = download_setup(&release(), &dir, |url| {
                Ok(if url == "sums" {
                    sums.clone().into_bytes()
                } else {
                    bytes.to_vec()
                })
            });
            assert_eq!(result.is_ok(), ok, "{sums}");
            assert_eq!(dir.join("touch_0.2.0_x64-setup.exe").exists(), ok);
        }
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn state_survives_restarts_and_defaults_to_checking() {
        let path = temp("state").join("update.json");
        let state = State::load_from(&path);
        assert!(state.check);
        assert_eq!(state.available(), None);
        let mut state = State {
            check: false,
            ..state
        };
        state.found(Some(&Release {
            tag: "v999.0.0".into(),
            page: "page".into(),
            assets: vec![],
        }));
        state.save_to(&path).unwrap();
        let loaded = State::load_from(&path);
        assert_eq!(loaded, state);
        assert_eq!(loaded.available(), Some("999.0.0"));
        state.found(None);
        assert_eq!(state.available(), None);
        std::fs::write(&path, "broken").unwrap();
        assert!(State::load_from(&path).check);
    }
}

/// Talks to GitHub: `cargo test -p touch live_github -- --ignored --nocapture`.
#[cfg(test)]
mod live {
    use super::*;
    #[test]
    #[ignore]
    fn live_github() {
        eprintln!("unmetered: {}", unmetered());
        eprintln!("self_updating: {}", self_updating());
        let result = check();
        eprintln!("check: {result:?}");
        assert!(result.is_ok());
    }
}
