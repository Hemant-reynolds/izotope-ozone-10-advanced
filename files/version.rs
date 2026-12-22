//! Static build info for Izotope Ozone 10 Advanced.

pub const BUILD_VERSION: &str  = "v3.2.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "0e02c986f905";
pub const BUILD_TIMESTAMP: u64 = 1711410019;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Izotope Ozone 10 Advanced", BUILD_VERSION, BUILD_CHANNEL)
}
