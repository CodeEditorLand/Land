//! # LibraryStore::Test::Connection::derive_folds_the_reducer_graph_into_edges: derive folds the reducer graph into edges
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_folds_the_reducer_graph_into_edges` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("derive");

	LibraryStore::Flow::Reducer::Write(
		&At,

		&LibraryStore::Flow::Reducer::Defaults(),
	)
	.expect("write reducers");

	let Rows = Connection::Derive::Fn(&At).expect("derive");

	assert!(Rows.iter().any(|Each| {
		Each.From == "Tree::Derive"
			&& Each.To == "Capability::Derive"
			&& Each.Kind == "Order"
	}));

	assert_eq!(
		Connection::Write(&At, &Rows).expect("write derived"),

		Rows.len()
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Flow::Connection;

use crate::Support::Shared::Scratch::Fn as Scratch;
