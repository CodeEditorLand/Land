//! # Composite::Structure::Proposal::Proposal::Check: Proposal::Check

impl Proposal {
	/// Check the proposal's shape and digest.
	pub fn Check(&self) -> Result<(), String> {
		self.Check_Shape()?;

		if self.Digest != crate::Foundation::Seal::Digest_Of::Fn(&self.Text()) {
			return Err(format!(
				"proposal `{}` digest does not match its text",
				self.ID
			));
		}

		Ok(())
	}
}

use super::ProposalProposal as Proposal;
use crate::Foundation::Seal::{
	Digest::SealDigest as Digest,
	Digest_Of::Fn as Digest_Of,
};
