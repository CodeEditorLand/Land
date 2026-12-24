//! # Syntactic::Rust::Push: Push

use syn::{Item, UseTree};

use crate::Summary as Summary;

/// Record one declaration.
pub(in crate::Rust) fn Fn(Into:&mut Vec<Summary::Item::Struct>, Kind:&str, Name:String) {
	Into.push(Summary::Item::Struct { Kind:Kind.to_string(), Name });
}
