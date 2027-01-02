//! # Hosted::ExtensionCompatibility::Range::Accepts: whether a range accepts the installed version

/// Whether `Range` accepts the installed `Version`; an unparseable range or
/// an unversioned package is accepted conservatively.
pub fn Fn(Range: &str, Version: Option<&str>) -> bool {
	match Version {
		Some(Version) => Satisfies(Range, Version).unwrap_or(true),

		None => true,
	}
}

use super::Satisfies::Fn as Satisfies;
