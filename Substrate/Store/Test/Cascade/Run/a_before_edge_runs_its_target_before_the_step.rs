//! # LibraryStore::Test::Cascade::Run::a_before_edge_runs_its_target_before_the_step: a before edge runs its target before the step
//!
//! ## Contract
//!
//! - `Fn` pins the `a_before_edge_runs_its_target_before_the_step` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("before");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("B", "Tree::Derive", "Key::Collect", "Before")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	assert!(
		!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty(),

		"the Before target ran"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Flow::{Cascade, Connection};

use crate::Support::{
	Flow::Cascade::{Edge::Fn as Edge, Seed::Fn as Seed},
	Shared::Scratch::Fn as Scratch,
};
