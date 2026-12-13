//! Static build info for Impact Soundworks Koto Nation.

pub const BUILD_VERSION: &str  = "v2.5.0";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "95c31e3ae0f9";
pub const BUILD_TIMESTAMP: u64 = 1750081111;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Impact Soundworks Koto Nation", BUILD_VERSION, BUILD_CHANNEL)
}
