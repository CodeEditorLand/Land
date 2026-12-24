//! # LibraryStore::Test::Selection::an_empty_host_is_refused: an empty host is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `an_empty_host_is_refused` case as authored.

use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("", &["Window"], &[]),
		&Compositions,
		&Capabilities,
	)
	.expect_err("an empty host is refused");

	assert!(Error.contains("host"), "error names the missing host: {Error}");
}
