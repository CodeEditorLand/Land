//! # Hosted::ExtensionCompatibility::Version::Parse_Version_Core: parse the numeric major.minor.patch core of one version string

/// Parse the numeric `major.minor.patch` core of one version string.
pub fn Fn(Version: &str) -> Option<(u64, u64, u64)> {
	let Core = Version.trim().split(['-', '+']).next()?;

	let mut Parts = Core.split('.');

	let Major = Parts.next()?.parse::<u64>().ok()?;

	let Minor = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	Some((Major, Minor, Parts.next().unwrap_or("0").parse::<u64>().ok()?))
}
