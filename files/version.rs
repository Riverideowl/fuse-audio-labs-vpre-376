//! Static build info for Fuse Audio Labs Vpre 376.

pub const BUILD_VERSION: &str  = "v1.3.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "408f9660d6cd";
pub const BUILD_TIMESTAMP: u64 = 1715591911;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fuse Audio Labs Vpre 376", BUILD_VERSION, BUILD_CHANNEL)
}
