//! Static build info for Filmlight Baselight Student.

pub const BUILD_VERSION: &str  = "v4.9.12";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "f3b3c032e277";
pub const BUILD_TIMESTAMP: u64 = 1780401528;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Filmlight Baselight Student", BUILD_VERSION, BUILD_CHANNEL)
}
