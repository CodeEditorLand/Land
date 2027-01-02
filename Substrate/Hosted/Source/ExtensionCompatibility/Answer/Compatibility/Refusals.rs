//! # Hosted::ExtensionCompatibility::Answer::Compatibility::Refusals: the refusal reasons, empty when compatible

impl super::Enum {
	/// The refusal reasons, empty when compatible.
	pub fn Refusals(&self) -> &[Refusal] {
		match self {
			Self::Compatible => &[],

			Self::Refused(Reasons) => Reasons,
		}
	}
}

use super::super::Refusal::Enum as Refusal;
