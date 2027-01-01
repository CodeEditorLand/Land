//! # Syntactic::Rust::Join: Join

/// One specifier from a prefix and a leaf.
pub(in crate::Rust) fn Fn(Prefix: &[String], Leaf: &str) -> String {
	if Prefix.is_empty() {
		return Leaf.to_string();
	}

	format!("{}::{}", Prefix.join("::"), Leaf)
}

use syn::{Item, UseTree};
