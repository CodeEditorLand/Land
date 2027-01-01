//! # LibraryStore::Test::Support::Lifecycle::Terminal::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

/// One terminal row of the Terminal table.
pub fn Fn(
	ID: &str,

	Owner: &str,

	Kind: &str,

	Trigger: &str,

	Code: &str,

	Cleanup: &[&str],
) -> Terminal::Type {
	Terminal::Type {
		Cleanup: Cleanup.iter().map(|Each| Each.to_string()).collect(),

		Code: String::from(Code),

		Gate: String::from("cargo test -p Build"),

		ID: String::from(ID),

		Kind: String::from(Kind),

		Owner: String::from(Owner),

		Trigger: String::from(Trigger),
	}
}

use LibraryStore::Lifecycle::Terminal;
