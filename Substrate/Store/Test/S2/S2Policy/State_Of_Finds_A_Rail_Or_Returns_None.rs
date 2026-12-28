//! # LibraryStore::Test::S2Policy::State_Of_Finds_A_Rail_Or_Returns_None: State Of Finds A Rail Or Returns None
//!
//! ## Contract
//!
//! - `Fn` pins the `State_Of_Finds_A_Rail_Or_Returns_None` case as authored.

#[test]
fn Fn() {

	let Row = S2::Family::Policy::Defaults();

	assert_eq!(
		S2::Family::Policy::State_Of::Fn(&Row, "Rail/Capability.TauriIPC"),

		Some("On")
	);

	assert_eq!(S2::Family::Policy::State_Of::Fn(&Row, "Rail/Unknown"), None);
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
