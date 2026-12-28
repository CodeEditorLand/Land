//! # LibraryStore::Derived::Migration::All: the closed registry of migration steps
//!
//! ## Contract
//!
//! - `Fn` MUST return every registered migration step; a schema version bump
//!   MUST register its step here in the same change.
//!
//! ## Limits
//!
//! - No implicit or generated steps; every step is authored with its transform.

/// Every registered migration step.
pub fn Fn() -> &'static [Step::Type] { &[] }

use super::Step;
