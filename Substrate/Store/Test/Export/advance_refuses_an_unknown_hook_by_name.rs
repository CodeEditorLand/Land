//! # LibraryStore::Test::Export::advance_refuses_an_unknown_hook_by_name: advance refuses an unknown hook by name
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_refuses_an_unknown_hook_by_name` case as authored.

#[test]
fn Fn() {
	let Steps = Planned();

	let Fault = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "bogus", "Ran", "digest-1", "cmd", "gate", "r1",
	)
	.unwrap_err();

	assert!(
		Fault.contains("bogus"),
		"the refusal must name the hook, got: {Fault}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Ran::Fn as Ran;
