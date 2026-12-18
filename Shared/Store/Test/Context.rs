//! # Store::Context test: reducer context and lifecycle dispatch

use std::path::PathBuf;

use Store::{Context, Reducer};

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-context-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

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
		Sender:"alice".to_string(),

		Timestamp:"2026-12-18T03:00:00Z".to_string(),

		Connection:"conn-1".to_string(),

		Auth:"token".to_string(),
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
		Id:"Keys::Collect".to_string(),

		Element:"Store".to_string(),

		Kind:"Derive".to_string(),

		Lifecycle:"Init".to_string(),

		Reads:vec![],

		Writes:vec!["Keys".to_string()],
	};

	Reducer::Write(&At, &[Init]).expect("write init reducer");

	let Ran = Reducer::Run_Lifecycle(&At, "Init").expect("run init");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Keys::Collect");

	let Keys = Store::Keys::Read(&At).expect("keys");

	assert!(!Keys.is_empty(), "the init reducer ran");

	let Connected =
		Reducer::Run_Lifecycle(&At, "Connected").expect("run connected");

	assert!(Connected.is_empty());

	let _ = std::fs::remove_file(&At);
}
