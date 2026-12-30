//! # LibraryStore::Test::S2Cell::A_Key_That_Is_Not_16_Hex_Is_Refused: A Key That Is Not 16 Hex Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Key_That_Is_Not_16_Hex_Is_Refused` case as authored.

#[test]
fn Fn() {

	assert!(Spatial::Cell::Address::Parse_Key::Fn("xyz").is_err());

	assert!(Spatial::Cell::Address::Parse_Key::Fn("000000000000000").is_err());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
