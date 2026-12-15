//! Static build info for Toon Boom Harmony 24 Essentials.

pub const BUILD_VERSION: &str  = "v2.7.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "359db5a4422c";
pub const BUILD_TIMESTAMP: u64 = 1796910340;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Toon Boom Harmony 24 Essentials", BUILD_VERSION, BUILD_CHANNEL)
}
