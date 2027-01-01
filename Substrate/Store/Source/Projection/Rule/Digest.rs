//! # LibraryStore::Projection::Rule::Digest: the self-sealing digest of one rule
//!
//! ## Contract
//!
//! - `Fn(<Rule>) -> String`: the digest MUST be SHA-256 over
//!   `ID|Target|Kind|Inputs` (inputs joined with `,`).
//! - `Rule::Validate` MUST refuse a row whose `Digest` does not match `Fn`.
//!
//! ## Limits
//!
//! - Pure over the row's identity and inputs; no store is opened.
//! - One digest rule: `Rule::Digest::Fn` is the only spelling.

/// SHA-256 over the rule's identity and inputs.
pub fn Fn(Each:&crate::Projection::Rule::Type) -> String {

	let Inputs = Each.Inputs.join(",");

	Operational::Seal::Digest::Fn(&[
		&Each.ID,

		&Each.Target,

		&Each.Kind,

		&Inputs,
	])
}
