//! Finding, checking and saving a newer PyDE.
//!
//! The list of the newest release is the `latest.json` that PyDE has always
//! published, and each file is signed with the same minisign key. Nothing is
//! written to disk unless its signature is good.

use std::collections::HashMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;

const MANIFEST: &str = "https://github.com/mhasancy/pyde/releases/latest/download/latest.json";
const DOWNLOADS: &str = "https://github.com/mhasancy/pyde/releases/download/";
/// Where a learner can download PyDE by hand.
pub const RELEASES_PAGE: &str = "https://github.com/mhasancy/pyde/releases/latest";
/// The public half of the release key, the same one `main` checks against.
const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDYyRDQ3NjMwNzUxODVFQTEKUldTaFhoaDFNSGJVWXQ2YldoL1VqSXdVaTNzRU9Sbk93MXNRNkhNdzBZT2VBbzAvV3RYeGhGT2wK";
const LARGEST_DOWNLOAD: u64 = 300 * 1024 * 1024;

#[derive(Deserialize)]
struct Manifest {
    version: String,
    platforms: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    url: String,
    signature: String,
}

/// A newer release that has a file for this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub version: String,
    url: String,
    signature: String,
}

/// The name `latest.json` gives this computer's file.
fn platform(os: &str, arch: &str) -> String {
    let system = match os {
        "macos" => "darwin",
        // Older Linux clients reserve linux-<arch> for a Tauri update bundle.
        "linux" => return format!("linux-{arch}-deb"),
        other => other,
    };
    format!("{system}-{arch}")
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

/// The update in `manifest`, when it is newer than `current`.
fn newer(manifest: &str, current: &str, platform: &str) -> Result<Option<Update>, String> {
    let unreadable = || "PyDE could not read the list of releases.".to_string();
    let mut manifest: Manifest = serde_json::from_str(manifest).map_err(|_| unreadable())?;
    let latest = numbers(&manifest.version).ok_or_else(unreadable)?;
    if latest <= numbers(current).ok_or_else(unreadable)? {
        return Ok(None);
    }
    let entry = manifest
        .platforms
        .remove(platform)
        .filter(|entry| entry.url.starts_with(DOWNLOADS))
        .ok_or("A newer PyDE is out, but it has no file for this computer.")?;
    Ok(Some(Update {
        version: manifest.version,
        url: entry.url,
        signature: entry.signature,
    }))
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .https_only(true)
        .build()
        .into()
}

/// Asks whether a PyDE newer than `current` has been released.
pub fn check(current: &str) -> Result<Option<Update>, String> {
    let manifest = agent(Duration::from_secs(20))
        .get(MANIFEST)
        .call()
        .and_then(|mut answer| answer.body_mut().read_to_string())
        .map_err(|_| "PyDE could not look for updates. Check your internet connection.")?;
    newer(
        &manifest,
        current,
        &platform(std::env::consts::OS, std::env::consts::ARCH),
    )
}

/// Checks `data` against a signature, written the way `latest.json` writes
/// it: a whole minisign file in base64. The signed comment names the file,
/// so an older release cannot be passed off as `version`.
fn verify(data: &[u8], signature: &str, version: &str) -> Result<(), String> {
    let text = |encoded: &str| {
        STANDARD
            .decode(encoded.trim())
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
    };
    let good = || {
        let key = PublicKey::decode(&text(PUBLIC_KEY)?).ok()?;
        let signature = Signature::decode(&text(signature)?).ok()?;
        key.verify(data, &signature, true).ok()?;
        signature
            .trusted_comment()
            .contains(&format!("_{version}_"))
            .then_some(())
    };
    good().ok_or_else(|| "The download is not signed by PyDE, so it was thrown away.".to_string())
}

/// Downloads the update, checks its signature and saves it in a new folder.
pub fn download(update: &Update) -> Result<PathBuf, String> {
    let failed = |_| "PyDE could not download the update. Try again later.".to_string();
    let data = agent(Duration::from_secs(600))
        .get(&update.url)
        .call()
        .and_then(|mut answer| {
            answer
                .body_mut()
                .with_config()
                .limit(LARGEST_DOWNLOAD)
                .read_to_vec()
        })
        .map_err(failed)?;
    verify(&data, &update.signature, &update.version)?;

    let unsaved = |_| "PyDE could not save the update on this computer.".to_string();
    let name = update.url.rsplit('/').next().unwrap_or_default();
    let folder = tempfile::Builder::new()
        .prefix("pyde-update-")
        .tempdir()
        .map_err(unsaved)?
        .keep();
    let path = folder.join(name);
    std::fs::File::create_new(&path)
        .and_then(|mut file| file.write_all(&data))
        .map_err(unsaved)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: &str, url: &str) -> String {
        format!(
            r#"{{"version":"{version}","platforms":{{"windows-x86_64":{{"url":"{url}","signature":"s"}}}}}}"#
        )
    }

    #[test]
    fn only_a_newer_release_is_an_update() {
        let url = format!("{DOWNLOADS}v0.10.0/PyDE_0.10.0_x64-setup.exe");
        let found = newer(&manifest("0.10.0", &url), "0.9.1", "windows-x86_64").unwrap();
        assert_eq!(found.unwrap().version, "0.10.0");
        for current in ["0.10.0", "1.0.0"] {
            let found = newer(&manifest("0.10.0", &url), current, "windows-x86_64");
            assert_eq!(found, Ok(None));
        }
    }

    #[test]
    fn debian_packages_do_not_replace_the_older_linux_update_format() {
        let url = format!("{DOWNLOADS}v0.5.0/PyDE_0.5.0_amd64.deb");
        let manifest = manifest("0.5.0", &url).replace("windows-x86_64", "linux-x86_64-deb");
        let update = newer(&manifest, "0.4.0", &platform("linux", "x86_64"))
            .unwrap()
            .unwrap();
        assert_eq!(update.url, url);
        assert!(newer(&manifest, "0.4.0", "linux-x86_64").is_err());
        assert_eq!(platform("windows", "x86_64"), "windows-x86_64");
        assert_eq!(platform("macos", "aarch64"), "darwin-aarch64");
    }

    #[test]
    fn a_file_from_elsewhere_or_for_another_computer_is_refused() {
        let elsewhere = manifest("9.0.0", "https://example.com/setup.exe");
        assert!(newer(&elsewhere, "0.4.0", "windows-x86_64").is_err());
        let ours = manifest("9.0.0", &format!("{DOWNLOADS}v9.0.0/x.exe"));
        assert!(newer(&ours, "0.4.0", "darwin-aarch64").is_err());
        assert!(newer("not json", "0.4.0", "windows-x86_64").is_err());
    }

    #[test]
    fn a_download_without_a_good_signature_is_refused() {
        assert!(verify(b"data", "", "9.0.0").is_err());
        assert!(verify(b"data", "bm90IGEgc2lnbmF0dXJl", "9.0.0").is_err());
    }
}
