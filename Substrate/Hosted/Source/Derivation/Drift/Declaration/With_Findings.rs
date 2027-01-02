//! # Hosted::Derivation::Drift::Declaration::With_Findings: fold the derivation error findings into the drift report

impl super::Struct {
	/// Fold the derivation's error findings into the drift report.
	pub fn With_Findings(mut self, Findings: &[DerivationFinding]) -> Self {
		self.Findings = Findings.to_vec();

		self
	}
}

use crate::Derivation::Finding as DerivationFinding;
