//! # LibraryStore::Interface::Host::Dispersion::Override::Digest_For

use super::*;

/// SHA-256 over the override's identity, target and guard.
pub fn Fn(Each:&Type) -> String {
	let Precedence = Each.Precedence.to_string();

	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Contract,
		&Each.Port,
		&Each.Host,
		&Each.Provider,
		&Precedence,
		&Each.Guard,
	])
}
