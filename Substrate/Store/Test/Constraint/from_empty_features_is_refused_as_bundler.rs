//! # LibraryStore::Test::Constraint::from_empty_features_is_refused_as_bundler: from empty features is refused as bundler
//!
//! ## Contract
//!
//! - `Fn` pins the `from_empty_features_is_refused_as_bundler` case as
//!   authored.

#[test]
fn Fn() {

	let Error = LibraryStore::Contract::Constraint::From::Fn("Browser", &[])
		.expect_err("a profile with no features has no host");

	assert!(
		Error.contains("no features") && Error.contains("bundler"),

		"error names the bundler profile: {Error}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
