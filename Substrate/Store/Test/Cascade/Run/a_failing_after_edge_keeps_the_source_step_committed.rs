//! # LibraryStore::Test::Cascade::Run::a_failing_after_edge_keeps_the_source_step_committed: a failing after edge keeps the source step committed
//!
//! ## Contract
//!
//! - `Fn` pins the `a_failing_after_edge_keeps_the_source_step_committed` case
//!   as authored.

#[test]
fn Fn() {

	let At = Scratch("after-fail");

	Seed(&At);

	Connection::Write(&At, &[Edge("F", "Tree::Derive", "Nope::Run", "After")])
		.expect("write connection");

	let Err(Why) = Cascade::Run::Fn(&At) else {
		panic!("a failing After edge must fail the cascade");
	};

	assert!(Why.contains("Nope::Run"), "names the failing target: {Why}");

	assert!(
		LibraryStore::Flow::Reduction::Latest::Fn(&At, "Tree::Derive")
			.expect("reduction")
			> 0,

		"the source step committed before the After edge failed"
	);

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::Flow::{Cascade, Connection};

use crate::Support::{
	Flow::Cascade::{Edge::Fn as Edge, Seed::Fn as Seed},
	Shared::Scratch::Fn as Scratch,
};
