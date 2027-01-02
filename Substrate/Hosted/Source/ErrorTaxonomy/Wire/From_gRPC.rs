//! # Hosted::ErrorTaxonomy::Wire::From_gRPC: resolve a gRPC status code to its canonical row

/// Resolve a gRPC status code to its canonical row.
pub fn Fn(Status: u32) -> &'static super::super::Entry::Struct {
	super::super::Lookup::Classify::Fn(super::gRPC_Fallback::Fn(Status))
}
