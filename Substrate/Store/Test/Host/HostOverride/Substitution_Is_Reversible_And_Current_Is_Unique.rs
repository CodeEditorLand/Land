//! # LibraryStore::Test::HostOverride::Substitution_Is_Reversible_And_Current_Is_Unique: Substitution Is Reversible And Current Is Unique
//!
//! ## Contract
//!
//! - `Fn` pins the `Substitution_Is_Reversible_And_Current_Is_Unique` case as
//!   authored.

#[test]
fn Fn() {

	let Each = Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active");

	assert_eq!(
		Host::Dispersion::Substitution::Current::Fn(
			"Host/Contract",

			&[Each.clone()]
		)
		.expect("current")
		.map(|One| One.ID.clone())
		.as_deref(),

		Some("Tauri-to-GPUI")
	);

	let Reverse = Host::Dispersion::Substitution::Swap::Fn(&Each);

	assert_eq!(Reverse.State, "Rollback");

	assert_eq!(Reverse.From, "GPUI");

	assert_eq!(Reverse.To, "Tauri");

	assert_eq!(
		Reverse.Digest,

		Host::Dispersion::Substitution::Digest_For::Fn(&Reverse)
	);

	assert!(
		Host::Dispersion::Substitution::Validate(Path::new(""), &Reverse)
			.is_ok(),

		"the rollback row validates"
	);

	assert!(
		Host::Dispersion::Substitution::Current::Fn(
			"Host/Contract",

			&[Reverse]
		)
		.expect("current")
		.is_none(),

		"a rollback row is not the active swap"
	);

	let Second = Sub_Row("Tauri-to-Node", "Tauri", "Node", "Active");

	let Error = Host::Dispersion::Substitution::Current::Fn(
		"Host/Contract",

		&[Each.clone(), Second],
	)
	.expect_err("two active swaps refuse");

	assert!(
		Error.contains("active substitutions"),

		"the refusal names the ambiguity: {Error}"
	);

	let mut Bad = Each.clone();

	Bad.To = Bad.From.clone();

	Bad.Digest = Host::Dispersion::Substitution::Digest_For::Fn(&Bad);

	assert!(
		Host::Dispersion::Substitution::Validate(Path::new(""), &Bad).is_err()
	);

	let mut Bad = Each.clone();

	Bad.State = String::from("Gone");

	Bad.Digest = Host::Dispersion::Substitution::Digest_For::Fn(&Bad);

	assert!(
		Host::Dispersion::Substitution::Validate(Path::new(""), &Bad).is_err()
	);

	let mut Bad = Each.clone();

	Bad.Digest = String::from("0000");

	assert!(
		Host::Dispersion::Substitution::Validate(Path::new(""), &Bad).is_err()
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostOverride::Sub_Row::Fn as Sub_Row,
	Shared::Scratch::Fn as Scratch,
};
