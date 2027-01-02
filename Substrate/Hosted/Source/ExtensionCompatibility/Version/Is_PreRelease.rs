//! # Hosted::ExtensionCompatibility::Version::Is_PreRelease: whether a version carries a semver pre-release suffix

/// Whether a version string carries a semver pre-release suffix
/// (`1.2.3-beta.1`); build metadata (`+build`) does not count.
pub fn Fn(Version: &str) -> bool {
	let Core = Version.split('+').next().unwrap_or(Version);

	Core.split_once('-').is_some()
}
