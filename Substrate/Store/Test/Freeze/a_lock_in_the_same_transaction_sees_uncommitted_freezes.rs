//! # LibraryStore::Test::Freeze::a_lock_in_the_same_transaction_sees_uncommitted_freezes: a lock in the same transaction sees uncommitted freezes
//!
//! ## Contract
//!
//! - `Fn` pins the `a_lock_in_the_same_transaction_sees_uncommitted_freezes` case as authored.

#[test]
fn Fn() {
	let At = Scratch("compose");

	let Rows = vec![Row(
		"macos-arm64-desktop",
		"Platform",
		"vs/base/common/platform",
		"isMacintosh",
		"true",
	)];

	let Count = Rows.len() as u32;

	let Digest = Freeze::Set_Digest::Fn(&Rows);

	LibraryStore::Foundation::Family::Txn::Fn(&At, || {
		Freeze::Write(&At, &Rows)?;

		Lock::Write(
			&At,
			&[Lock::Type {
				Count,
				Derivation:"test".to_string(),
				Digest,
				ID:"macos-arm64-desktop/Current".to_string(),
				Variant:"macos-arm64-desktop".to_string(),
			}],
		)?;

		Ok(())
	})
	.expect("composed freeze+lock in one transaction");

	assert_eq!(Lock::Read(&At).expect("locks").len(), 1);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Build::Freeze;
use LibraryStore::Build::Lock;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Build::Freeze::Row::Fn as Row;
