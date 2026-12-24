//! # LibraryStore::Test::Hook::a_hook_with_an_unknown_phase_is_refused: a hook with an unknown phase is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_hook_with_an_unknown_phase_is_refused` case as authored.

#[test]
fn Fn() {
	let At = Scratch("refuse");

	let mut Bad = Row("Bad", 1);

	Bad.Phase = "During".to_string();

	assert!(Hook::Write(&At, &[Bad]).is_err());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Hook;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Hook::Row::Fn as Row;
