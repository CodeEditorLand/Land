//! # Hosted::ExtensionCompatibility::Proposal::Evaluate_Proposals: evaluate every requested API proposal against the declared and granted lists

/// Evaluate every requested API proposal against the declared and granted
/// lists.
pub fn Fn(
	Declared: &[String],

	Granted: &[String],

	Requested: &[String],
) -> Compatibility {
	let mut Outcome = Compatibility::Compatible;

	for Proposal in Requested {
		Outcome =
			Outcome.Combine(Proposal_Allowed(Declared, Granted, Proposal));
	}

	Outcome
}

use super::Proposal_Allowed::Fn as Proposal_Allowed;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
