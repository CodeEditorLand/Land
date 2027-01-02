//! # Hosted::ExtensionCompatibility::Dependency::Missing_Dependencies: declared dependencies absent from the installed list

/// The declared dependencies not present in `Installed` (case-insensitive
/// identifier comparison), preserving declaration order.
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,

	Installed: &[String],
) -> Vec<String> {
	Manifest
		.ExtensionDependencies
		.iter()
		.filter(|Each| {
			!Installed.iter().any(|Present| Same_Extension_ID(Present, Each))
		})
		.cloned()
		.collect()
}

use super::Same_Extension_ID::Fn as Same_Extension_ID;
