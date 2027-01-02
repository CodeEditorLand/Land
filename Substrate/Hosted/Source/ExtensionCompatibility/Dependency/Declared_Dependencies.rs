//! # Hosted::ExtensionCompatibility::Dependency::Declared_Dependencies: the extension dependencies of a parsed manifest

/// The extension dependencies of a parsed manifest.
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,
) -> Vec<String> {
	Manifest.ExtensionDependencies.clone()
}
