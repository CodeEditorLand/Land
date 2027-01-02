//! # Hosted::ExtensionCompatibility::Proposal::Proposal_Allowed: whether one API proposal is both declared by the extension and granted by the product

/// Whether one API proposal is both declared by the extension and granted by
/// the product.
pub fn Fn(
	Declared: &[String],

	Granted: &[String],

	Proposal: &str,
) -> Compatibility {
	if !Declared.iter().any(|Each| Each == Proposal) {
		return Compatibility::Refuse(Refusal::ProposalNotDeclared {
			Proposal: Proposal.to_string(),
		});
	}

	if !Granted.iter().any(|Each| Each == Proposal) {
		return Compatibility::Refuse(Refusal::ProposalNotGranted {
			Proposal: Proposal.to_string(),
		});
	}

	Compatibility::Compatible
}

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
