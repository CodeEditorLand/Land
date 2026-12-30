//! # Build::Build::Digest: Build::Digest

impl Build {

	/// Stable digest of the rendered directives.
	pub fn Digest(&self) -> Kernel::Identity::Digest::Type {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}

use super::Struct as Build;
