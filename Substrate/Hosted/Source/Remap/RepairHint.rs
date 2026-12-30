//! # Hosted::Remap::RepairHint: the closed repair menu for a refusal
//!
//! ## Contract
//!
//! - `Widen`: retain the source key as a residue with `Widen`.
//! - `Reduce`: supply a `Combine` and use `CollisionPolicy::Reduce`.
//! - `SupplyWitness`: provide a structural witness or a runtime `Scanned`.
//! - `NarrowDomain`: bound the source domain so the structural rule applies.
//! - `UseRuntimeVerification`: use `Scanned` for opaque keys.
//! - `UseSequential`: use explicit `LastWinsSequential` when overwrite is
//!   genuinely intended.
//!
//! ## Limits
//!
//! - A hint names a direction; it does not execute a repair.

/// The closed repair menu for a refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepairHint {

	/// Retain the source key as a residue.
	Widen,

	/// Supply an associative reducer.
	Reduce,

	/// Supply a structural or runtime witness.
	SupplyWitness,

	/// Bound the source domain.
	NarrowDomain,

	/// Use runtime verification.
	UseRuntimeVerification,

	/// Use the explicit sequential overwrite policy.
	UseSequential,
}
