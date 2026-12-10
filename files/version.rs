//! Static build info for Ansys Hfss 2024 R2.

pub const BUILD_VERSION: &str  = "v2.1.2";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2533b683040b";
pub const BUILD_TIMESTAMP: u64 = 1760217615;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ansys Hfss 2024 R2", BUILD_VERSION, BUILD_CHANNEL)
}
