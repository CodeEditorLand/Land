//! # LibraryStore::Test::Cascade::Run::an_after_edge_runs_after_the_step_commits: an after edge runs after the step commits
//!
//! ## Contract
//!
//! - `Fn` pins the `an_after_edge_runs_after_the_step_commits` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("after");

	Seed(&At);

	Connection::Write(
		&At,

		&[Edge("A", "Tree::Derive", "Key::Collect", "After")],
	)
	.expect("write connection");

	Cascade::Run::Fn(&At).expect("cascade");

	assert!(
		!LibraryStore::Inventory::Key::Read(&At).expect("keys").is_empty(),

		"the After target ran"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Flow::{Cascade, Connection};

use crate::Support::{
	Flow::Cascade::{Edge::Fn as Edge, Seed::Fn as Seed},
	Shared::Scratch::Fn as Scratch,
};
