//! # Hosted::ErrorTaxonomy::Lookup::Unknown: the catch-all error row

/// The catch-all row (`common.internal.unknown`).
pub fn Fn() -> &'static Struct {
	Find::Fn(UnknownCode::Const)
		.expect("the taxonomy must define common.internal.unknown")
}

use super::super::Entry::Struct;
use super::Find;
use super::UnknownCode;
