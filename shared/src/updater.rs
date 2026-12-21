// Manual update check against GitHub Releases (platform-agnostic).
//
// This only reports whether a newer release exists. It never downloads
// or installs anything; the user gets new versions from the Releases page.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static CHECKING: AtomicBool = AtomicBool::new(false);

/// GitHub repository used for update checks.
pub const GITHUB_REPOSITORY: &str = "kimchi5005/SaveMyEyes";
pub const RELEASES_URL: &str = "https://github.com/kimchi5005/SaveMyEyes/releases";
const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/kimchi5005/SaveMyEyes/releases/latest";

/// Application version, taken from the workspace package version in the
/// root Cargo.toml (e.g. "26.1.0"). Change the version there only; the
/// UI display and this update check both follow it.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version as shown in the UI: "26.1.0" is displayed as "26.1".
pub fn display_version() -> &'static str {
    display_version_of(APP_VERSION)
}

/// Display form of a version: a trailing ".0" patch component is dropped,
/// so "26.2.0" shows as "26.2" while "26.2.1" stays "26.2.1".
pub fn display_version_of(version: &str) -> &str {
    version.strip_suffix(".0").unwrap_or(version)
}

#[derive(Debug)]
pub enum UpdateResult {
    /// The latest release is not newer than the running version.
    NoUpdate,
    /// A newer release exists. `url` is its GitHub Releases page.
    UpdateAvailable { version: String, url: String },
    /// The check could not be completed (offline, no release yet, ...).
    Error(String),
}

/// Check GitHub Releases for a newer version than the running one.
/// This runs synchronously — call from a background thread.
pub fn check_for_update() -> UpdateResult {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return UpdateResult::Error("Already checking".into());
    }

    let result = do_check(APP_VERSION);
    CHECKING.store(false, Ordering::SeqCst);
    result
}

fn do_check(current_version: &str) -> UpdateResult {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .build();
    let response = match agent
        .get(LATEST_RELEASE_API_URL)
        .set("User-Agent", &format!("SaveMyEyes/{}", APP_VERSION))
        .set("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(r) => r,
        // Includes 404 when the repository has no published release yet.
        Err(e) => return UpdateResult::Error(format!("Request failed: {}", e)),
    };

    let body = match response.into_string() {
        Ok(b) => b,
        Err(e) => return UpdateResult::Error(format!("Failed to read response: {}", e)),
    };

    let release: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => return UpdateResult::Error(format!("Failed to parse response: {}", e)),
    };

    let tag = match release.get("tag_name").and_then(|v| v.as_str()) {
        Some(tag) if !tag.trim().is_empty() => tag.trim(),
        _ => return UpdateResult::Error("Latest release has no version tag".into()),
    };
    let latest_version = tag.strip_prefix('v').unwrap_or(tag);

    if parse_version(latest_version).is_none() {
        return UpdateResult::Error(format!("Unrecognized release version: {}", tag));
    }

    let url = release
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(RELEASES_URL)
        .to_string();

    if version_newer(latest_version, current_version) {
        UpdateResult::UpdateAvailable {
            version: latest_version.to_string(),
            url,
        }
    } else {
        UpdateResult::NoUpdate
    }
}

/// Parse a dotted numeric version ("26.1", "v26.2.0") into its components.
fn parse_version(version: &str) -> Option<Vec<u32>> {
    let version = version.strip_prefix('v').unwrap_or(version);
    if version.is_empty() {
        return None;
    }
    version
        .split('.')
        .map(|part| part.parse::<u32>().ok())
        .collect()
}

/// Returns true if `a` is newer than `b`. Missing components count as 0,
/// so "26.1" and "26.1.0" are equal.
pub fn version_newer(a: &str, b: &str) -> bool {
    let (Some(va), Some(vb)) = (parse_version(a), parse_version(b)) else {
        return false;
    };
    for i in 0..va.len().max(vb.len()) {
        let ca = va.get(i).copied().unwrap_or(0);
        let cb = vb.get(i).copied().unwrap_or(0);
        if ca != cb {
            return ca > cb;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(version_newer("26.2", "26.1.0"));
        assert!(version_newer("v26.2", "26.1"));
        assert!(version_newer("26.10", "26.9"));
        assert!(version_newer("26.1.1", "26.1"));
        assert!(!version_newer("26.1", "26.1.0"));
        assert!(!version_newer("26.1.0", "26.1"));
        assert!(!version_newer("26.1", "26.2"));
        assert!(!version_newer("not-a-version", "26.1"));
    }

    #[test]
    fn display_version_drops_trailing_zero_patch() {
        assert_eq!(display_version_of("26.1.0"), "26.1");
        assert_eq!(display_version_of("26.1.1"), "26.1.1");
        assert_eq!(display_version_of("26.1"), "26.1");
    }
}
