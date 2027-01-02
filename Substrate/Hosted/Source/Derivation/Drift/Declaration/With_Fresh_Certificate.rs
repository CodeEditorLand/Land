//! # Hosted::Derivation::Drift::Declaration::With_Fresh_Certificate: supply the fresh engine certificate for the certificate check

impl super::Struct {
	/// Supply the fresh engine certificate for the certificate check.
	pub fn With_Fresh_Certificate(mut self, Fresh: Certificate) -> Self {
		self.Fresh_Certificate = Some(Fresh);

		self
	}
}

use crate::Derivation::Certificate;
