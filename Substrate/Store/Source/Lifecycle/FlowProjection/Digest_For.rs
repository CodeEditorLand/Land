//! # LibraryStore::Lifecycle::FlowProjection::Digest_For: SHA-256 over the projection's identity, rails, output and status

/// SHA-256 over the projection's identity, rails, output and status.
pub fn Fn(Each: &Type) -> String {
	let mut Rails = Each.Rails.clone();

	Rails.sort();

	let Rails = Rails.join(";");

	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Template,
		&Each.Selection,
		&Rails,
		&Each.Output_Digest,
		&Each.Output_Kind,
		&Each.Status,
	])
}

use super::*;
