//! # LibraryStore::Test::Provider::Swallow_Rules_Map_Each_Active_Provider_Kind: Swallow Rules Map Each Active Provider Kind
//!
//! ## Contract
//!
//! - `Fn` pins the `Swallow_Rules_Map_Each_Active_Provider_Kind` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Provider::Native::Fn as Native;
use crate::Support::Inventory::Provider::Discard::Fn as Discard;

#[test]
fn Fn() {
	let Row = vec![Native(), Discard()];

	let Rules = Provider::Swallow_Rules::Fn(&Row);

	let Find = |Pattern:&str| {
		Rules
			.iter()
			.find(|Each| Each.0 == Pattern)
			.map(|Each| (Each.1.clone(), Each.2.clone()))
	};

	assert_eq!(
		Find("statusbar:set"),
		Some((String::from("SWALLOW"), String::from("Wind")))
	);

	assert_eq!(
		Find("telemetry:*"),
		Some((String::from("DISCARD"), String::from("None")))
	);

	let mut Retired = Row[0].clone();

	Retired.State = String::from("Retired");

	Retired.Digest = Provider::Digest_For::Fn(&Retired);

	assert!(
		Provider::Swallow_Rules::Fn(&[Retired])
			.iter()
			.all(|Each| Each.0 != "statusbar:set"),
		"a retired provider contributes no rule"
	);
}
