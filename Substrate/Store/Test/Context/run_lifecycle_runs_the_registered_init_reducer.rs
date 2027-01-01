//! # LibraryStore::Test::Context::run_lifecycle_runs_the_registered_init_reducer: run lifecycle runs the registered init reducer
//!
//! ## Contract
//!
//! - `Fn` pins the `run_lifecycle_runs_the_registered_init_reducer` case as
//!   authored.

#[test]
fn Fn() {
	let At = Scratch("lifecycle");

	Reducer::Write(
		&At,
		&[Reducer::Type {
			Element: "Store".to_string(),

			ID: "Key::Collect".to_string(),

			Kind: "Derive".to_string(),

			Lifecycle: "Init".to_string(),

			Reads: vec![],

			Writes: vec!["Keys".to_string()],
		}],
	)
	.expect("write init reducer");

	let Ran = Reducer::Run_Lifecycle::Fn(&At, "Init").expect("run init");

	assert_eq!(Ran.len(), 1);

	assert_eq!(Ran[0].0, "Key::Collect");

	assert!(
		!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty(),
		"the init reducer ran"
	);

	assert!(
		Reducer::Run_Lifecycle::Fn(&At, "Connected")
			.expect("run connected")
			.is_empty()
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use Operational::Context;
use LibraryStore::Flow::Reducer;

use crate::Support::Shared::Scratch::Fn as Scratch;
