//! # LibraryStore::Test::View::the_safe_change_allow_list_matches_spacetimedb: the safe change allow list matches spacetimedb
//!
//! ## Contract
//!
//! - `Fn` pins the `the_safe_change_allow_list_matches_spacetimedb` case as authored.

#[test]
fn Fn() {
	assert!(Operational::Migration::Safe::Fn("AddTable"));

	assert!(Operational::Migration::Safe::Fn("PrivateToPublic"));

	assert!(Operational::Migration::Safe::Fn("RemoveUnique"));

	assert!(!Operational::Migration::Safe::Fn("DropColumn"));

	assert!(!Operational::Migration::Safe::Fn("RenameTable"));
}

use std::path::PathBuf;
use LibraryStore::Build::Migration;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;
