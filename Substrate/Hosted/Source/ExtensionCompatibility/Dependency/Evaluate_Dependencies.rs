//! # Hosted::ExtensionCompatibility::Dependency::Evaluate_Dependencies: evaluate required extension dependencies into typed refusals

/// Evaluate required extension dependencies, returning one typed refusal per
/// missing (or malformed) dependency.
pub fn Fn(
	Manifest: &crate::ExtensionManifest::Manifest::Struct,

	Installed: &[String],
) -> Compatibility {
	let mut Outcome = Compatibility::Compatible;

	for Dependency in Missing_Dependencies(Manifest, Installed) {
		if !Is_Valid_Extension_ID(&Dependency) {
			Outcome = Outcome.Combine(Compatibility::Refuse(
				Refusal::DependencyInvalid { Extension: Dependency },
			));

			continue;
		}

		Outcome = Outcome.Combine(Compatibility::Refuse(
			Refusal::DependencyMissing { Extension: Dependency },
		));
	}

	Outcome
}

use super::Is_Valid_Extension_ID::Fn as Is_Valid_Extension_ID;
use super::Missing_Dependencies::Fn as Missing_Dependencies;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
