//! Static build info for Waves Cla Drums.

pub const BUILD_VERSION: &str  = "v3.1.23";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "a6c9cb063e3f";
pub const BUILD_TIMESTAMP: u64 = 1710956321;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Cla Drums", BUILD_VERSION, BUILD_CHANNEL)
}
