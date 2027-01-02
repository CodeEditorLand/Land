//! # Hosted::Derivation::Drift::Finding::New: build one drift finding

impl super::Struct {
	/// Build one drift finding.
	pub fn New(
		Kind: Kind,

		Subject: impl Into<String>,

		Detail: impl Into<String>,

		Regen: &str,
	) -> Self {
		Self {
			Kind,
			Subject: Subject.into(),
			Detail: Detail.into(),
			Regen: Regen.to_string(),
		}
	}
}

use super::Kind::Enum as Kind;
