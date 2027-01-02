//! # Hosted::Derivation::Drift::Report::Into_Result: convert the report into the Result gate convention

impl super::Struct {
	/// Convert the report into the `Result<(), String>` gate convention.
	pub fn Into_Result(self) -> Result<(), String> {
		if self.Findings.is_empty() {
			return Ok(());
		}

		Err(self.Messages().join("; "))
	}
}
