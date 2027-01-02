//! # Hosted::ExtensionManifest::Inventory::IsShippedBuiltin: whether a built-in directory is shipped in the product inventory

/// Whether a built-in directory is shipped in the product inventory: not
/// denied, not hidden, not test-only and not excluded by the build.
pub fn Fn(
	Directory: &str,

	Excluded: &[String],

	Deny: &[&str],

	TestOnly: &[&str],
) -> bool {
	IsIncludedBuiltin(Directory, Excluded, Deny, TestOnly, false)
}

use super::IsIncludedBuiltin::Fn as IsIncludedBuiltin;
