//! # LibraryStore::Build::Freeze::Digest_For: SHA-256 over the frozen constant's identity and value

/// SHA-256 over the frozen constant's identity and value.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.Variant,
		&Each.Kind,
		&Each.Target,
		&Each.Key,
		&Each.Value,
	])
}

use super::*;
