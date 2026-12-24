//! # LibraryStore::Test::State::Apply::apply_refuses_a_delta_for_another_state: apply refuses a delta for another state
//!
//! ## Contract
//!
//! - `Fn` pins the `apply_refuses_a_delta_for_another_state` case as authored.

use LibraryStore::Lifecycle::Delta;
use LibraryStore::Lifecycle::State;
use crate::Support::Lifecycle::State::Start::Fn as Start;
use crate::Support::Lifecycle::State::Step::Fn as Step;

#[test]
fn Fn() {
	let One = Start();

	let mut Other = Step(1, 2, "d0", "d1", true);

	Other.State = String::from("Document/file:///test/b.txt");

	assert!(State::Apply::Fn(&One, &Other).is_err());
}
