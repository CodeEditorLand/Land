//! # Hosted::ExtensionCompatibility::VSIX::Pin_Matches_Manifest: whether a built-in pin matches the parsed staged manifest

/// Whether a built-in pin (`Name@Version`) matches the parsed manifest of the
/// archive it staged.
pub fn Fn(
	Pin_Name: &str,

	Pin_Version: &str,

	Manifest: &crate::ExtensionManifest::Manifest::Struct,
) -> Compatibility {
	let mut Outcome = Compatibility::Compatible;

	if !Pin_Name.eq_ignore_ascii_case(Manifest.ID.trim()) {
		Outcome =
			Outcome.Combine(Compatibility::Refuse(Refusal::PinMismatch {
				Field: "name",

				Expected: Pin_Name.to_string(),

				Actual: Manifest.ID.clone(),
			}));
	}

	if Pin_Version.trim() != Manifest.Version.trim() {
		Outcome =
			Outcome.Combine(Compatibility::Refuse(Refusal::PinMismatch {
				Field: "version",

				Expected: Pin_Version.to_string(),

				Actual: Manifest.Version.clone(),
			}));
	}

	Outcome
}

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
