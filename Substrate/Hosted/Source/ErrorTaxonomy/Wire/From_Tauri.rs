//! # Hosted::ErrorTaxonomy::Wire::From_Tauri: resolve a Tauri invoke error code to its row

/// Resolve a Tauri invoke error code to its row; unknown codes yield catch-all.
pub fn Fn(Code: &str) -> &'static Struct {
	Table::Const.iter().find(|Each| Each.Tauri == Code).unwrap_or_else(Unknown::Fn)
}

use super::super::Entry::Struct;
use super::super::Entry::Table;
use super::super::Lookup::Unknown;
