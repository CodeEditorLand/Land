//! # Hosted::Derivation::Drift::Report::Is_Fresh: whether every declared item is fresh and valid

impl super::Struct {
	/// True when every declared item is fresh and valid.
	pub fn Is_Fresh(&self) -> bool { self.Findings.is_empty() }
}
