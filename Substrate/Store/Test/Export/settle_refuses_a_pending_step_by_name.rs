//! # LibraryStore::Test::Export::settle_refuses_a_pending_step_by_name: settle refuses a pending step by name
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_a_pending_step_by_name` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Workflow::Procedure::Settle::Fn(
			&Planned(),

			"debug-mountain-abc"
		)
		.unwrap_err(),

		"step `Procedure/Export/resolve` is Pending: only a ran step settles"
	);
}

use crate::Support::{
	Interface::Export::Planned::Fn as Planned,
	Shared::Fixture::Struct as Fixture,
};
