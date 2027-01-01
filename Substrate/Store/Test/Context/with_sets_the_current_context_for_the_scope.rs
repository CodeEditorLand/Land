//! # LibraryStore::Test::Context::with_sets_the_current_context_for_the_scope: with sets the current context for the scope
//!
//! ## Contract
//!
//! - `Fn` pins the `with_sets_the_current_context_for_the_scope` case as
//!   authored.

#[test]
fn Fn() {
	let Ctx = Context::Type::New(Context::Type::Body {
		Auth: "token".to_string(),

		Connection: "conn-1".to_string(),

		Database: "store".to_string(),

		Seed: 42,

		Sender: "alice".to_string(),

		Timestamp: "2026-12-18T03:00:00Z".to_string(),
	});

	assert_eq!(
		Context::With::Fn(Ctx.clone(), || Ok(Context::Current::Fn()))
			.expect("with succeeds"),
		Ctx
	);

	assert_eq!(
		Context::Current::Fn(),
		Context::Type::Anonymous::Fn(),
		"the previous context is restored"
	);
}

use std::path::PathBuf;

use Operational::Context;
use LibraryStore::Flow::Reducer;

use crate::Support::Shared::Scratch::Fn as Scratch;
