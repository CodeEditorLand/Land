//! # Cfg::Cfg::Digest: Cfg::Digest

impl Cfg {

	/// The cfg set's stable digest over its text form.
	pub fn Digest(&self) -> Kernel::Identity::Digest::Type {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}

use super::Struct as Cfg;
