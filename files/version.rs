//! Static build info for 8Dio Hybrid Tools Series.

pub const BUILD_VERSION: &str  = "v4.4.18";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0b72a80333c0";
pub const BUILD_TIMESTAMP: u64 = 1763092758;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "8Dio Hybrid Tools Series", BUILD_VERSION, BUILD_CHANNEL)
}
