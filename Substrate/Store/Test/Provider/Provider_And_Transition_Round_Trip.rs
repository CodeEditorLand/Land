//! # LibraryStore::Test::Provider::Provider_And_Transition_Round_Trip: Provider And Transition Round Trip
//!
//! ## Contract
//!
//! - `Fn` pins the `Provider_And_Transition_Round_Trip` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let At = Scratch("provider");

	Provider::Write(&At, &Provider::Defaults()).expect("writes providers");

	Transition::Write(&At, &Transition::Defaults())
		.expect("writes transitions");

	assert_eq!(
		Provider::Read(&At).expect("reads providers").len(),
		Provider::Defaults().len()
	);

	assert_eq!(
		Transition::Read(&At).expect("reads transitions").len(),
		Transition::Defaults().len()
	);

	let _ = std::fs::remove_file(&At);
}
