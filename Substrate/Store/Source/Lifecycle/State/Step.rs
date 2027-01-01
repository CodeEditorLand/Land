//! # LibraryStore::Lifecycle::State::Step: one document step as the event stream reports it
//!
//! ## Contract
//!
//! - `StateStepRow` MUST carry the version the step lands on, the changes it
//!   applied, the content digest after it and the dirty flag the workbench
//!   reported for it.
//!
//! ## Limits
//!
//! - A plain input record; `State::Replay::Fn` owns the derivation.

/// One document step as the event stream reports it.
pub struct StateStepRow {
	/// The version the step lands on.
	pub VersionTo: i64,

	/// The changes the step applied.
	pub Changes: Vec<crate::Lifecycle::Delta::Change>,

	/// The content digest after the step.
	pub AfterDigest: String,

	/// The dirty flag the workbench reported for the step.
	pub Dirty: bool,
}
