//! # Hosted::ErrorTaxonomy::Catalog::NLS_Key: stable NLS key for one error code

/// Stable NLS key for one error code.
pub fn Fn(Code: &str) -> String { format!("error.{Code}") }
