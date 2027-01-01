//! # LibraryStore::Test::Support::Contract::Selection::Composition: Composition fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Composition` fixture.

/// One composition fixture row.
pub fn Fn(
	ID: &str,

	Capabilities: &[&str],

	Roots: &[&str],
) -> LibraryStore::Contract::Composition::Type {
	LibraryStore::Contract::Composition::Type {
		Capabilities: Capabilities
			.iter()
			.map(|Each| String::from(*Each))
			.collect(),

		ID: String::from(ID),

		Roots: Roots.iter().map(|Each| String::from(*Each)).collect(),
	}
}
