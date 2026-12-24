//! # LibraryStore::Test::S2Policy::Policies_Round_Trip_Through_The_Store: Policies Round Trip Through The Store
//!
//! ## Contract
//!
//! - `Fn` pins the `Policies_Round_Trip_Through_The_Store` case as authored.

#[test]
fn Fn() {
	let At = Scratch("s2-policy");

	S2::Family::Policy::Write(&At, &S2::Family::Policy::Defaults()).expect("writes policies");

	let Back = S2::Family::Policy::Read(&At).expect("reads policies");

	assert_eq!(Back.len(), 3);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;
use LibraryStore::Inventory::S2;
use crate::Support::Shared::Scratch::Fn as Scratch;
