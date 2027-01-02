//! # Hosted::ErrorTaxonomy::Entry::Telemetry_Event: telemetry event template for one row

impl super::Struct {
	/// Telemetry event template for this row.
	pub fn Telemetry_Event(&self) -> &'static str {
		super::super::Catalog::Telemetry_Event::Fn(self.Severity)
	}
}
