//! # Hosted::ExtensionCompatibility::Range::Exact_Pin: whether a range is the exact installed version

/// Whether `Range` is the exact installed version `Version` (after trimming
/// a leading `=` or `v`), so a prerelease pin such as `0.0.2-205` prefers
/// `0.0.2-205` over another suffix with the same numeric core.
pub fn Fn(Range: &str, Version: &str) -> bool {
	let Range = Range.trim();

	let Range = Range.strip_prefix('=').unwrap_or(Range).trim();

	let Range = Range.strip_prefix('v').unwrap_or(Range);

	Range == Version.trim()
}
