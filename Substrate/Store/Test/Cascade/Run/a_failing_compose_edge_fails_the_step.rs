//! # LibraryStore::Test::Cascade::Run::a_failing_compose_edge_fails_the_step: a failing compose edge fails the step
//!
//! ## Contract
//!
//! - `Fn` pins the `a_failing_compose_edge_fails_the_step` case as authored.

use LibraryStore::Flow::Cascade;
use LibraryStore::Flow::Connection;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Cascade::Edge::Fn as Edge;
use crate::Support::Flow::Cascade::Seed::Fn as Seed;

#[test]
fn Fn() {
	let At = Scratch("fail");

	Seed(&At);

	Connection::Write(
		&At,
		&[Edge("F", "Tree::Derive", "Nope::Run", "Compose")],
	)
	.expect("write connection");

	let Err(Why) = Cascade::Run::Fn(&At) else {
		panic!("a failing edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	let _ = std::fs::remove_file(&At);
}
