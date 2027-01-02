//! # Hosted::ErrorTaxonomy::Vocabulary::Severity: severity word shared with the diagnostic primitive

// Severity word shared with the diagnostic primitive (`Diagnostic::Severity`).
Carrier::Define_Closed_Enum!(
	Enum,
	Labels = ["debug", "info", "warn", "error"],
	Debug,
	Info,
	Warn,
	Error
);
