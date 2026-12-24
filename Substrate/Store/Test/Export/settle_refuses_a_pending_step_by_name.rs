//! # LibraryStore::Test::Export::settle_refuses_a_pending_step_by_name: settle refuses a pending step by name
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_a_pending_step_by_name` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Planned::Fn as Planned;

#[test]
fn Fn() {
	let Steps = Planned();

	let Fault = LibraryStore::Workflow::Procedure::Settle::Fn(&Steps, "debug-mountain-abc")
		.unwrap_err();

	assert_eq!(
		Fault,
		"step `Procedure/Export/resolve` is Pending: only a ran step settles"
	);
}
