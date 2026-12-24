//! # LibraryStore::Test::Surface::A_Complete_Surface_Is_Accepted: A Complete Surface Is Accepted
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Surface_Is_Accepted` case as authored.

#[test]
fn Fn() {
	assert!(Surface::Validate(Path::new(""), &Row()).is_ok());
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;
