//! # Build::Build::Digest: Build::Digest

use super::Struct as Build;

impl Build {
	/// Stable digest of the rendered directives.
	pub fn Digest(&self) -> Kernel::Identity::Digest::Type {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}
