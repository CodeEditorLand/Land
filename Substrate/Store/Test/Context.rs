//! # LibraryStore::Test::Context: reducer context and lifecycle dispatch
//!
//! ## Contract
//!
//! - `Context::Current()` MUST return the anonymous context outside `With`.
//! - `Context::With(<Context>, <Fn>)` MUST set the current context for the
//!   scope, return `<Fn>`'s result and restore the previous context afterwards
//!   (mechanism: `Result`).
//! - `Reducer::Run_Lifecycle(<Store>, "Init")` MUST run registered `Init`
//!   reducers and write their rows; `"Connected"` with none registered MUST
//!   return an empty list.
//! - `Context::For_Lifecycle(<Phase>, <Owner>, <Connection>)` MUST set `Sender`
//!   and `Database` to `<Owner>`, keep `Connection` only for `Connected`, and
//!   leave it empty for `Init` and `Scheduled`.
//! - `Context::Random_At(<Seed>, <Index>)` MUST be deterministic per seed and
//!   index; `Context::Random()` MUST draw the first value for the current seed.
//!
//! ## Limits
//!
//! - Covers only the `Init`, `Connected` and `Scheduled` phases; other
//!   lifecycle names are not exercised.
//! - Scratch files are removed at the end of each test.
//!
//! Because: the context is scoped ambient state, so restoration and the
//! deterministic RNG are the invariants.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use Operational::Context;
use LibraryStore::Reducer;

mod Support;

use Support::Scratch;

#[test]
fn the_current_context_is_anonymous_outside_with() {
	let At = Scratch("anon");

	let Current = Context::Current();

	assert_eq!(Current, Context::Type::Anonymous());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn with_sets_the_current_context_for_the_scope() {
	let Ctx = Context::Type {
		Auth:"token".to_string(),

		Connection:"conn-1".to_string(),

		Database:"store".to_string(),

		Seed:42,

		Sender:"alice".to_string(),

		Timestamp:"2026-12-18T03:00:00Z".to_string(),
	};

	let Seen = Context::With(Ctx.clone(), || Ok(Context::Current()))
		.expect("with succeeds");

	assert_eq!(Seen, Ctx);

	assert_eq!(
		Context::Current(),
		Context::Type::Anonymous(),
		"the previous context is restored"
	);
}

#[test]
fn run_lifecycle_runs_the_registered_init_reducer() {
	let At = Scratch("lifecycle");

	let Init = Reducer::Type {
		Element:"Store".to_string(),

		ID:"Key::Collect".to_string(),

		Kind:"Derive".to_string(),

		Lifecycle:"Init".to_string(),

		Reads:vec![],

		Writes:vec!["Keys".to_string()],
	};

	Reducer::Write(&At, &[Init]).expect("write init reducer");

	let Ran = Reducer::Run_Lifecycle(&At, "Init").expect("run init");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Key::Collect");

	let Keys = LibraryStore::Key::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the init reducer ran");

	let Connected =
		Reducer::Run_Lifecycle(&At, "Connected").expect("run connected");

	assert!(Connected.is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn lifecycle_phases_have_sender_and_connection_rules() {
	let Init = Context::For_Lifecycle("Init", "store-owner", "conn-1");

	assert_eq!(Init.Sender, "store-owner");

	assert!(Init.Connection.is_empty());

	assert_eq!(Init.Database, "store-owner");

	let Connected =
		Context::For_Lifecycle("Connected", "store-owner", "conn-9");

	assert_eq!(Connected.Sender, "store-owner");

	assert_eq!(Connected.Connection, "conn-9");

	let Scheduled =
		Context::For_Lifecycle("Scheduled", "store-owner", "conn-9");

	assert_eq!(Scheduled.Sender, "store-owner");

	assert!(Scheduled.Connection.is_empty());
}

#[test]
fn the_deterministic_rng_repeats_for_the_same_seed() {
	assert_eq!(Context::Random_At(42, 0), Context::Random_At(42, 0));

	assert_ne!(Context::Random_At(42, 0), Context::Random_At(42, 1));

	let mut Ctx = Context::Type::Anonymous();

	Ctx.Seed = 7;

	let First =
		Context::With(Ctx.clone(), || Ok(Context::Random())).expect("draw");

	let Second = Context::With(Ctx, || Ok(Context::Random())).expect("draw");

	assert_eq!(First, Second, "same seed, same first draw");

	assert_eq!(First, Context::Random_At(7, 0));
}
