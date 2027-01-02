//! # Hosted::ErrorTaxonomy::Wire::From_HTTP: resolve an HTTP status code to its canonical row

/// Resolve an HTTP status code to its canonical row.
pub fn Fn(Status: u16) -> &'static super::super::Entry::Struct {
	super::super::Lookup::Classify::Fn(super::HTTP_Fallback::Fn(Status))
}
