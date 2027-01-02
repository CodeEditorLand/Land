//! # Hosted::Derivation::Drift::Declaration::With_Outputs: declare the fresh rendered artifacts

impl super::Struct {
	/// Declare the fresh rendered artifacts.
	pub fn With_Outputs(mut self, Outputs: Vec<Artifact>) -> Self {
		self.Outputs = Outputs;

		self
	}
}

use crate::Derivation::Artifact;
