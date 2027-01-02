//! # Hosted::Derivation::Drift::Report::Messages: the detail text of every finding

impl super::Struct {
	/// The detail text of every finding.
	pub fn Messages(&self) -> Vec<String> {
		self.Findings.iter().map(|Each| Each.Detail.clone()).collect()
	}
}
