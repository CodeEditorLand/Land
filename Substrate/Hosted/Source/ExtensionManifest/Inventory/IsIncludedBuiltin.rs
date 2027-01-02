//! # Hosted::ExtensionManifest::Inventory::IsIncludedBuiltin: whether a built-in directory belongs to the scanned inventory

/// Whether a built-in directory belongs to the scanned inventory under the
/// launch's test-extension policy: not denied, not hidden, not excluded by the
/// build, and test-only names are admitted only when `IncludeTestOnly` is set.
pub fn Fn(
	Directory: &str,

	Excluded: &[String],

	Deny: &[&str],

	TestOnly: &[&str],

	IncludeTestOnly: bool,
) -> bool {
	!Directory.starts_with('.')
		&& !IsDeniedDirectory(Directory, Deny)
		&& (IncludeTestOnly || !IsTestOnlyExtension(Directory, TestOnly))
		&& !Excluded.iter().any(|Each| Each == Directory)
}

use super::IsDeniedDirectory::Fn as IsDeniedDirectory;
use super::IsTestOnlyExtension::Fn as IsTestOnlyExtension;
