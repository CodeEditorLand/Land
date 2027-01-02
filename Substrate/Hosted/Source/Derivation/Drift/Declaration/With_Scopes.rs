//! # Hosted::Derivation::Drift::Declaration::With_Scopes: declare owned output directories or globs for extra detection

impl super::Struct {
	/// Declare owned output directories or globs for extra detection.
	pub fn With_Scopes(mut self, Scopes: &[&str]) -> Self {
		self.Scopes = Scopes.iter().map(|Each| (*Each).to_string()).collect();

		self
	}
}
