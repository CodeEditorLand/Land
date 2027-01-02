//! # LibraryStore::Knowledge::Concept::Digest_For: SHA-256 over the concept's identity and definition

/// SHA-256 over the concept's identity and definition.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Title,
		&Each.Family,
		&Each.Source,
		&Each.Definition,
		&Each.Status,
	])
}

use super::*;
