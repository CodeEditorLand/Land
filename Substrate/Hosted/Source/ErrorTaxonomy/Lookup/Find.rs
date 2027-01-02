//! # Hosted::ErrorTaxonomy::Lookup::Find: exact lookup by stable code

/// Exact lookup by stable code.
pub fn Fn(Code: &str) -> Option<&'static Struct> {
	Table::Const.iter().find(|Each| Each.Code == Code)
}

use super::super::Entry::Struct;
use super::super::Entry::Table;
