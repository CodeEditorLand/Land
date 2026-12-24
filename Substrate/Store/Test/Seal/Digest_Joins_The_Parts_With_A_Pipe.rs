//! # LibraryStore::Test::Seal::Digest_Joins_The_Parts_With_A_Pipe: Digest Joins The Parts With A Pipe
//!
//! ## Contract
//!
//! - `Fn` pins the `Digest_Joins_The_Parts_With_A_Pipe` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	assert_eq!(
		Operational::Seal::Digest::Fn(&["a", "b", "c"]),
		Projective::File::Digest_Of::Fn("a|b|c")
	);
}
