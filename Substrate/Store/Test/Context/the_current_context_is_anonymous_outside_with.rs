//! # LibraryStore::Test::Context::the_current_context_is_anonymous_outside_with: the current context is anonymous outside with
//!
//! ## Contract
//!
//! - `Fn` pins the `the_current_context_is_anonymous_outside_with` case as authored.

#[test]
fn Fn() {
	let At = Scratch("anon");

	let Current = Context::Current::Fn();

	assert_eq!(Current, Context::Type::Struct::Anonymous());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use Operational::Context;
use LibraryStore::Flow::Reducer;
use crate::Support::Shared::Scratch::Fn as Scratch;
