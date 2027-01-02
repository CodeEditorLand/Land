//! # LibraryStore::Inventory::S2::Family::Invocation::Digest_For: SHA-256 over the invocation's identity, shape, site, args, result, sequence and order

/// SHA-256 over the invocation's identity, shape, site, args, result,
/// sequence and order.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Shape,
		&Each.Site,
		&Each.Args.join(","),
		&Each.Result,
		&Each.Sequence,
		&Each.Seq.to_string(),
	])
}

use super::*;
