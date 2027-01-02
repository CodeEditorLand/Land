//! # LibraryStore::Lifecycle::ControlFlow::Digest_For: SHA-256 over the template's identity, kind, steps, ports, args and site

/// SHA-256 over the template's identity, kind, steps, ports, args and site.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Kind,
		&Each.Steps.join(";"),
		&Each.Ports.join(","),
		&Each.Args.join(","),
		&Each.Site,
	])
}

use super::*;
