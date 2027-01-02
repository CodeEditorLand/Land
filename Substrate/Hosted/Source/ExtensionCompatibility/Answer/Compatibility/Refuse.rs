//! # Hosted::ExtensionCompatibility::Answer::Compatibility::Refuse: one refusal answer

impl super::Enum {
	/// One refusal answer.
	pub fn Refuse(Reason: Refusal) -> Self { Self::Refused(vec![Reason]) }
}

use super::super::Refusal::Enum as Refusal;
