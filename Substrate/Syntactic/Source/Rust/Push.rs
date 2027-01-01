//! # Syntactic::Rust::Push: Push

/// Record one declaration.
pub(in crate::Rust) fn Fn(
	Into: &mut Vec<Summary::Item::SummaryItemRow>,

	Kind: &str,

	Name: String,
) {
	Into.push(Summary::Item::New(Kind.to_string(), Name));
}

use syn::{Item, UseTree};

use crate::Summary;
