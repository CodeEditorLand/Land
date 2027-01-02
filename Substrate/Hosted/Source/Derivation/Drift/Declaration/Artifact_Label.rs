//! # Hosted::Derivation::Drift::Declaration::Artifact_Label: artifact noun used in findings

/// Artifact noun used in findings, defaulting to `artifact`.
pub(super) fn Fn<'a>(Declaration: &'a Struct) -> &'a str {
	match Declaration.Label.is_empty() {
		true => "artifact",

		false => Declaration.Label.as_str(),
	}
}

use super::Struct;
