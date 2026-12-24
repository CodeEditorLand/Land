//! # Composite::Structure::Proposal::Proposal::Check: Proposal::Check

impl Proposal {
	/// Check the proposal's shape and digest.
	pub fn Check(&self) -> Result<(), String> {
		self.Check_Shape()?;

		let Expected = crate::Foundation::Seal::Digest_Of::Fn(&self.Text());

		if self.Digest != Expected {
			return Err(format!(
				"proposal `{}` digest does not match its text",
				self.ID
			));
		}

		Ok(())
	}
}

use super::Struct as Proposal;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;
