//! # LibraryStore::Test::Context::the_current_context_is_anonymous_outside_with: the current context is anonymous outside with
//!
//! ## Contract
//!
//! - `Fn` pins the `the_current_context_is_anonymous_outside_with` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("anon");

	assert_eq!(Context::Current::Fn(), Context::Type::Struct::Anonymous());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use Operational::Context;

use LibraryStore::Flow::Reducer;

use crate::Support::Shared::Scratch::Fn as Scratch;
