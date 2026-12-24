//! # LibraryStore::Test::Freeze::lock_verify_detects_a_changed_freeze: lock verify detects a changed freeze
//!
//! ## Contract
//!
//! - `Fn` pins the `lock_verify_detects_a_changed_freeze` case as authored.

#[test]
fn Fn() {
	let At = Scratch("verify");

	let First = Row(
		"macos-arm64-desktop",
		"Platform",
		"vs/base/common/platform",
		"isMacintosh",
		"true",
	);

	Freeze::Write(&At, &[First]).expect("write freeze");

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

	let Changed = Row(
		"macos-arm64-desktop",
		"Platform",
		"vs/base/common/platform",
		"isMacintosh",
		"false",
	);

	Freeze::Write(&At, &[Changed]).expect("write changed freeze");

	assert!(Lock::Verify::Fn(&At).is_err(), "the lock is now stale");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Build::Freeze;
use LibraryStore::Build::Lock;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Build::Freeze::Row::Fn as Row;
