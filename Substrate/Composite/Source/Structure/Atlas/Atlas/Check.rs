//! # Composite::Structure::Atlas::Atlas::Check: Atlas::Check

impl Atlas {

	/// Re-check the stored nodes and digest.
	pub fn Check(&self) -> Result<(), String> {
		if Self::New(self.Nodes.clone())?.Digest != self.Digest {
			return Err(String::from("atlas digest does not match its nodes"));
		}

		Ok(())
	}
}

use super::AtlasAtlas as Atlas;

use crate::Foundation::Seal::Digest::SealDigest as Digest;
