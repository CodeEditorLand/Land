//! # LibraryStore::Test::Freeze::a_lock_pins_the_variant_freeze_set: a lock pins the variant freeze set
//!
//! ## Contract
//!
//! - `Fn` pins the `a_lock_pins_the_variant_freeze_set` case as authored.

use std::path::PathBuf;
use LibraryStore::Build::Freeze;
use LibraryStore::Build::Lock;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Build::Freeze::Row::Fn as Row;

#[test]
fn Fn() {
	let At = Scratch("lock");

	Freeze::Write(
		&At,
		&[
			Row(
				"macos-arm64-desktop",
				"Platform",
				"vs/base/common/platform",
				"isMacintosh",
				"true",
			),
			Row(
				"macos-arm64-desktop",
				"Product",
				"product",
				"dataFolderName",
				"\".fiddee\"",
			),
			Row(
				"Server",
				"Platform",
				"vs/base/common/platform",
				"isMacintosh",
				"false",
			),
		],
	)
	.expect("write freezes");

	let Rows = Freeze::For_Variant::Fn(&At, "macos-arm64-desktop")
		.expect("variant freezes");

	assert_eq!(Rows.len(), 2);

	let Lock_Row = Lock::Type {
		Count:Rows.len() as u32,

		Derivation:"Maintain".to_string(),

		Digest:Freeze::Set_Digest::Fn(&Rows),

		ID:"macos-arm64-desktop/Release".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Lock::Write(&At, &[Lock_Row.clone()]).expect("write lock");

	let mut Stale = Lock_Row;

	Stale.Digest = "0000".to_string();

	assert!(Lock::Write(&At, &[Stale]).is_err(), "a stale lock is refused");

	let _ = std::fs::remove_file(&At);
}
