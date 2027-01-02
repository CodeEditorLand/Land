//! # Hosted::Derivation::Drift::Declaration::With_Inputs: declare input digest rows

impl super::Struct {
	/// Declare input digest rows.
	pub fn With_Inputs(mut self, Inputs: Vec<DigestRow>) -> Self {
		self.Inputs = Inputs;

		self
	}
}

use crate::Certificate::DigestRow;
