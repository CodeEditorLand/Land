//! # Hosted::ErrorTaxonomy::Catalog::Telemetry_Event: telemetry event template for one severity

/// Telemetry event template for one severity: Warn/Error map to the one
/// authored error event; Debug/Info are not telemetry-emitted.
pub fn Fn(Severity: Severity) -> &'static str {
	match Severity {
		Severity::Warn | Severity::Error => super::TelemetryErrorEvent::Const,

		_ => "",
	}
}

use super::super::Vocabulary::Severity::Enum as Severity;
