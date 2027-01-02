//! # LibraryStore::Inventory::S2::Family::Shape::Digest_For: SHA-256 over the shape's identity, kind, region, path, arity, emit digest and status

/// SHA-256 over the shape's identity, kind, region, path, arity, emit digest
/// and status.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Name,
		&Each.Kind,
		&Each.Region,
		&Each.Path,
		&Each.Arity.to_string(),
		&Each.Emit_Digest,
		&Each.Status,
	])
}

use super::*;
