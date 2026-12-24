//! # LibraryStore::Test::S2Reflow::A_Stale_Sequence_Is_Reflowed_And_Resealed: A Stale Sequence Is Reflowed And Resealed
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Stale_Sequence_Is_Reflowed_And_Resealed` case as authored.

#[test]
fn Fn() {
	let mut Each = S2::Family::Sequence::Defaults().remove(0);

	Each.Path = format!("{Root}>{Child}");

	Each.Region = String::new();

	let Before = S2::Address::Reflow::Stale_Sequences::Fn(&[Each.clone()]);

	assert_eq!(Before, vec![String::from("S2Sequence/Boot.Advance")]);

	let Out = S2::Address::Reflow::Sequence::Fn(&Each);

	assert_eq!(Out.Region, "0c00000000000000,1000000000000000");

	assert_ne!(Out.Digest, Each.Digest);

	assert!(
		S2::Family::Sequence::Validate(Path::new(""), &Out).is_ok(),
		"the reflowed row validates"
	);

	assert!(S2::Address::Reflow::Stale_Sequences::Fn(&[Out]).is_empty());
}

use std::path::Path;
use LibraryStore::Inventory::S2;
use crate::Support::Inventory::S2Reflow::Root::Const as Root;
use crate::Support::Inventory::S2Reflow::Child::Const as Child;
