//! # Build::Build::Digest: Build::Digest

impl Build {

	/// Stable digest of the rendered directives.
	pub fn Digest(&self) -> Kernel::Identity::Digest::IdentityDigest {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}

use super::BuildBuild as Build;
