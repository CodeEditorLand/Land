//! # LibraryStore::Test::Support::Lifecycle::Machine::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

/// One transition row of the machine table.
pub fn Fn(
	Machine: &str,

	From: &str,

	Event: &str,

	To: &str,

	Guard: &str,
) -> Machine::Type {
	Machine::Type {
		Event: String::from(Event),

		From: String::from(From),

		Guard: String::from(Guard),

		Machine: String::from(Machine),

		To: String::from(To),
	}
}

use std::path::Path;

use LibraryStore::Lifecycle::Machine;

use crate::Support::Shared::Scratch::Fn as Scratch;
