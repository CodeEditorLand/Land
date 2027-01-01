//! # LibraryStore::Lifecycle::Transition::Derive: candidate transitions from state families and
//! events
//!
//! ## Contract
//!
//! - `Candidates(Store, Family)` MUST read one `StateFamily` and same-module
//!   `Event` rows and emit candidate transitions `{ From, Event, To, Guard }`
//!   targetless (`To: "Any"`), guarded by event name.
//! - An unknown family name MUST be refused; a family with no events in its
//!   module MUST yield an empty list, never a guess.
//!
//! ## Limits
//!
//! - Derived on demand; the authored `Machine` table is not rewritten by this
//!   pass.
//! - Pure read of two tables.

/// One candidate transition.
pub struct Row {
	pub From: String,

	pub Event: String,

	pub To: String,

	pub Guard: String,
}

#[path = "Derive/Candidates.rs"]
pub mod Candidates;

use std::path::Path;
