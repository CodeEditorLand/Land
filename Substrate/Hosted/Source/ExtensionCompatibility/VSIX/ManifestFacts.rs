//! # Hosted::ExtensionCompatibility::VSIX::ManifestFacts: one manifest VSIX identity fields

/// One manifest's VSIX identity fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Publisher name from the manifest.
	pub Publisher: String,

	/// Extension name from the manifest.
	pub Name: String,

	/// Version string from the manifest.
	pub Version: String,
}
