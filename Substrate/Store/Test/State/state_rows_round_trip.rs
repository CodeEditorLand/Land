//! # LibraryStore::Test::State::state_rows_round_trip: state rows round trip
//!
//! ## Contract
//!
//! - `Fn` pins the `state_rows_round_trip` case as authored.

#[test]
fn Fn() {
	let At = Scratch("state");

	let Each = Start();

	State::Write(&At, &[Each.clone()]).expect("writes states");

	assert_eq!(State::Read(&At).expect("reads states"), vec![Each]);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;
use LibraryStore::Lifecycle::State;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Lifecycle::State::Start::Fn as Start;
