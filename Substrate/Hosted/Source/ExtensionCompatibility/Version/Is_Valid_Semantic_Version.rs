//! # Hosted::ExtensionCompatibility::Version::Is_Valid_Semantic_Version: whether a version is a valid three-component semantic version

/// Whether `Version` is a syntactically valid three-component semantic
/// version, optionally with prerelease/build metadata.
pub fn Fn(Version: &str) -> bool {
	let Text = Version.trim();

	if Text.is_empty() || Text != Version {
		return false;
	}

	let Without_Build = match Text.split_once('+') {
		Some((Before, Build)) => {
			if Build.is_empty()
				|| !Build
					.split('.')
					.all(|Part| !Part.is_empty() && Is_Semver_Identifier(Part))
			{
				return false;
			}

			Before
		},

		None => Text,
	};

	let (Core, Pre) = match Without_Build.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Without_Build, None),
	};

	let Parts: Vec<&str> = Core.split('.').collect();

	if Parts.len() != 3 {
		return false;
	}

	for Part in &Parts {
		if Part.is_empty() || !Part.bytes().all(|Byte| Byte.is_ascii_digit()) {
			return false;
		}

		if Part.len() > 1 && Part.starts_with('0') {
			return false;
		}
	}

	if let Some(Pre) = Pre {
		if Pre.is_empty()
			|| !Pre
				.split('.')
				.all(|Part| !Part.is_empty() && Is_Semver_Identifier(Part))
		{
			return false;
		}
	}

	true
}

use super::Is_Semver_Identifier::Fn as Is_Semver_Identifier;
