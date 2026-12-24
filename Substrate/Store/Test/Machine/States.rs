//! # LibraryStore::Test::Machine::States: the state set of one machine
//!
//! ## Contract
//!
//! - `Machine::States::Fn` MUST return every `From` and `To` state of the named
//!   machine, sorted and deduplicated.
//! - Rows of another machine MUST be excluded from the state set.
//!
//! ## Limits
//!
//! - Pure projection over explicit fixture rows; no store is opened and the
//!   authored `Defaults()` table is not exercised here.

pub mod States_Are_Derived_Sorted_And_Deduplicated;

pub mod States_Of_Another_Machine_Are_Excluded;
