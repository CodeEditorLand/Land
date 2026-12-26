//! # LibraryStore::Test::Freeze::lock_verify_detects_a_changed_freeze: lock verify detects a changed freeze
//!
//! ## Contract
//!
//! - `Fn` pins the `lock_verify_detects_a_changed_freeze` case as authored.

#[test]
fn Fn() {

	let At = Scratch("verify");

	Freeze::Write(
		&At,

		&[Row(
			"macos-arm64-desktop",

			"Platform",

			"vs/base/common/platform",

			"isMacintosh",

			"true",
		)],
	)
	.expect("write freeze");

	let Rows =
		Freeze::For_Variant::Fn(&At, "macos-arm64-desktop").expect("freezes");

	Lock::Write(
		&At,

		&[Lock::Type {
			Count:Rows.len() as u32,
			Derivation:"test".to_string(),
			Digest:Freeze::Set_Digest::Fn(&Rows),
			ID:"macos-arm64-desktop/Current".to_string(),
			Variant:"macos-arm64-desktop".to_string(),
		}],
	)
	.expect("write lock");

	Lock::Verify::Fn(&At).expect("fresh lock verifies");

	Freeze::Write(
		&At,

		&[Row(
			"macos-arm64-desktop",

			"Platform",

			"vs/base/common/platform",

			"isMacintosh",

			"false",
		)],
	)
	.expect("write changed freeze");

	assert!(Lock::Verify::Fn(&At).is_err(), "the lock is now stale");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Build::{Freeze, Lock};

use crate::Support::{
	Build::Freeze::Row::Fn as Row,
	Shared::{Fixture::Struct as Fixture, Scratch::Fn as Scratch},
};
