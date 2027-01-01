//! # Cfg::Cfg::Digest: Cfg::Digest

impl Cfg {

	/// The cfg set's stable digest over its text form.
	pub fn Digest(&self) -> Kernel::Identity::Digest::IdentityDigest {
		Kernel::Identity::DigestOf::Fn(&self.Text())
	}
}

use super::CfgCfg as Cfg;
