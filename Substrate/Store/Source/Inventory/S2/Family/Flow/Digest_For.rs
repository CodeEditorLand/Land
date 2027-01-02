//! # LibraryStore::Inventory::S2::Family::Flow::Digest_For: SHA-256 over the flow's identity, element, path, steps, inputs, outputs, reducer, checks, parent and cover

/// SHA-256 over the flow's identity, element, path, steps, inputs, outputs,
/// reducer, checks, parent and cover.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Element,
		&Each.Path,
		&Each.Steps.join(";"),
		&Each.Inputs.join(","),
		&Each.Outputs.join(","),
		&Each.Reducer,
		&Each.Checks.join(","),
		&Each.Parent,
		&Each.Region,
	])
}

use super::*;
