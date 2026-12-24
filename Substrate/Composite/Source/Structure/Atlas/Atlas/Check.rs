//! # Composite::Structure::Atlas::Atlas::Check: Atlas::Check

use super::Struct as Atlas;
use crate::Foundation::Seal::Digest::Type as Digest;

impl Atlas {
	/// Re-check the stored nodes and digest.
	pub fn Check(&self) -> Result<(), String> {
		let Rebuilt = Self::New(self.Nodes.clone())?;

		if Rebuilt.Digest != self.Digest {
			return Err(String::from("atlas digest does not match its nodes"));
		}

		Ok(())
	}
}
