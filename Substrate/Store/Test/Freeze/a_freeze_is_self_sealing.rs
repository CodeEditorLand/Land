//! # LibraryStore::Test::Freeze::a_freeze_is_self_sealing: a freeze is self sealing
//!
//! ## Contract
//!
//! - `Fn` pins the `a_freeze_is_self_sealing` case as authored.

#[test]
fn Fn() {

	let At = Scratch("seal");

	let Good = Row(
		"macos-arm64-desktop",

		"Platform",

		"vs/base/common/platform",

		"isMacintosh",

		"true",
	);

	Freeze::Write(&At, &[Good.clone()]).expect("write freeze");

	let mut Bad = Good;

	Bad.Value = "false".to_string();

	assert!(
		Freeze::Write(&At, &[Bad]).is_err(),

		"a tampered value breaks the seal"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Build::{Freeze, Lock};

use crate::Support::{
	Build::Freeze::Row::Fn as Row,
	Shared::{Fixture::Struct as Fixture, Scratch::Fn as Scratch},
};
