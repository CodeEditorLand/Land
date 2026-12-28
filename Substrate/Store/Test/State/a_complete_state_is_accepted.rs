//! # LibraryStore::Test::State::a_complete_state_is_accepted: a complete state is accepted
//!
//! ## Contract
//!
//! - `Fn` pins the `a_complete_state_is_accepted` case as authored.

#[test]
fn Fn() {

	assert!(State::Validate(Path::new(""), &Start()).is_ok());
}

use std::path::Path;

use LibraryStore::Lifecycle::State;

use crate::Support::{
	Lifecycle::State::Start::Fn as Start,
	Shared::Scratch::Fn as Scratch,
};
