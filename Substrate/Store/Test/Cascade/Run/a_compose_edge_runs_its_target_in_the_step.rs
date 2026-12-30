//! # LibraryStore::Test::Cascade::Run::a_compose_edge_runs_its_target_in_the_step: a compose edge runs its target in the step
//!
//! ## Contract
//!
//! - `Fn` pins the `a_compose_edge_runs_its_target_in_the_step` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("compose");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("C", "Tree::Derive", "Key::Collect", "Compose")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	assert!(
		!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty(),

		"the Compose target ran"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Flow::{Cascade, Connection};

use crate::Support::{
	Flow::Cascade::{Edge::Fn as Edge, Seed::Fn as Seed},
	Shared::Scratch::Fn as Scratch,
};
