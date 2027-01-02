//! # LibraryStore::Inventory::Provider::Digest_For: SHA-256 over the provider's identity, kind, handler, mock, owner, state and checks

/// SHA-256 over the provider's identity, kind, handler, mock, owner, state
/// and checks.
pub fn Fn(Each: &Type) -> String {
	let mut Checks = Each.Checks.clone();

	Checks.sort();

	let Checks = Checks.join(",");

	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Plane,
		&Each.Channel,
		&Each.Method,
		&Each.Kind,
		&Each.Handler,
		&Each.Mock,
		&Each.Owner,
		&Each.State,
		&Checks,
	])
}

use super::*;
