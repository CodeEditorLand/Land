//! # Hosted::ErrorTaxonomy::Wire::From_RPC: resolve an RPC error-frame code to its row

/// Resolve an RPC error-frame code to its row; unknown codes yield catch-all.
pub fn Fn(Code: &str) -> &'static Struct {
	Table::Const.iter().find(|Each| Each.RPC == Code).unwrap_or_else(Unknown::Fn)
}

use super::super::Entry::Struct;
use super::super::Entry::Table;
use super::super::Lookup::Unknown;
