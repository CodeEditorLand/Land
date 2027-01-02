//! # Hosted::Derivation::Drift::Declaration::With_Label: set the artifact noun used in findings

impl super::Struct {
	/// Set the artifact noun used in findings.
	pub fn With_Label(mut self, Label: &str) -> Self {
		self.Label = Label.to_string();

		self
	}
}
