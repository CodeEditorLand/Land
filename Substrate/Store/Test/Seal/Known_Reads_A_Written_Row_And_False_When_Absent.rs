//! # LibraryStore::Test::Seal::Known_Reads_A_Written_Row_And_False_When_Absent: Known Reads A Written Row And False When Absent
//!
//! ## Contract
//!
//! - `Fn` pins the `Known_Reads_A_Written_Row_And_False_When_Absent` case as
//!   authored.

#[test]
fn Fn() {

	assert!(!Seal::Known(
		Path::new(""),

		Tabular::Storage::Table::Host::Surface::Mechanism::Const,

		"channel-registration"
	));

	let At = Scratch("seal");

	Mechanism::Write(&At, &Mechanism::Defaults()).expect("writes mechanisms");

	assert!(Seal::Known(
		&At,

		Tabular::Storage::Table::Host::Surface::Mechanism::Const,

		"channel-registration"
	));

	assert!(!Seal::Known(
		&At,

		Tabular::Storage::Table::Host::Surface::Mechanism::Const,

		"nowhere"
	));

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::{Foundation::Seal, Inventory::Mechanism};

use crate::Support::Shared::Scratch::Fn as Scratch;
