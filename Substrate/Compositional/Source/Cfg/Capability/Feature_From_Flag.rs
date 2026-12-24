//! # Cfg::Capability::Feature_From_Flag: Feature_From_Flag

/// The feature spelling of a cfg flag (`land_cap_window` -> `window`; any
/// other flag is returned unchanged).
pub fn Fn(Flag:&str) -> &str {
	Flag.strip_prefix("land_cap_").unwrap_or(Flag)
}
