//! # Hosted::Derivation::Drift::Declaration::With_Certificate: declare the root-relative committed certificate artifact

impl super::Struct {
	/// Declare the root-relative committed certificate artifact.
	pub fn With_Certificate(mut self, Relative: &str) -> Self {
		self.Certificate = Some(Relative.to_string());

		self
	}
}
