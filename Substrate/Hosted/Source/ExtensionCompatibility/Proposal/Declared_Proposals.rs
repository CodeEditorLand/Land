//! # Hosted::ExtensionCompatibility::Proposal::Declared_Proposals: the API proposals a parsed manifest declares

/// The API proposals a parsed manifest declares (already sorted/deduplicated
/// by `Hosted::ExtensionManifest::Parse::Fn`).
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,
) -> Vec<String> {
	Manifest.EnabledAPIProposals.clone()
}
