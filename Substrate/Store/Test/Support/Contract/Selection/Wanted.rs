//! # LibraryStore::Test::Support::Contract::Selection::Wanted: Wanted fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Wanted` fixture.

/// One constraint fixture row: the active constraint set the solver consumes.
pub fn Fn(
	Host: &str,

	Required: &[&str],

	Forbidden: &[&str],
) -> LibraryStore::Contract::Constraint::Type {
	LibraryStore::Contract::Constraint::Type {
		Forbidden: Forbidden.iter().map(|Each| String::from(*Each)).collect(),

		Host: String::from(Host),

		ID: String::from("Active"),

		Required: Required.iter().map(|Each| String::from(*Each)).collect(),
	}
}
