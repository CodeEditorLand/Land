//! # Hosted::ExtensionCompatibility::Dependency::Declared_Pack: the extension pack members of a parsed manifest

/// The extension pack members of a parsed manifest.
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,
) -> Vec<String> {
	Manifest.ExtensionPack.clone()
}
