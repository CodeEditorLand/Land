//! # LibraryStore::Test::Hook::dispatch_runs_the_attached_reducer: dispatch runs the attached reducer
//!
//! ## Contract
//!
//! - `Fn` pins the `dispatch_runs_the_attached_reducer` case as authored.

#[test]
fn Fn() {
	let At = Scratch("dispatch");

	Hook::Write(&At, &[Row("Store/HostEntry/Keys", 1)]).expect("write hook");

	let Ran = Hook::Dispatch::Fn(&At, "Host_Entry", "After").expect("dispatch");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Store/HostEntry/Keys");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Hook;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Hook::Row::Fn as Row;
