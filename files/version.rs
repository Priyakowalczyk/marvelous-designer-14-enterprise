//! Static build info for Marvelous Designer 14 Enterprise.

pub const BUILD_VERSION: &str  = "v2.5.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a13736f49fa1";
pub const BUILD_TIMESTAMP: u64 = 1751963263;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Marvelous Designer 14 Enterprise", BUILD_VERSION, BUILD_CHANNEL)
}
