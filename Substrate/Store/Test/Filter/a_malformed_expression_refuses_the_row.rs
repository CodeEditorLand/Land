//! # LibraryStore::Test::Filter::a_malformed_expression_refuses_the_row: a malformed expression refuses the row
//!
//! ## Contract
//!
//! - `Fn` pins the `a_malformed_expression_refuses_the_row` case as authored.

#[test]
fn Fn() {

	let Row = serde_json::json!({ "sender": "alice" });

	assert!(Filter::Allows::Fn("sender=alice", &Row));

	assert!(!Filter::Allows::Fn("sender alice", &Row));

	assert!(!Filter::Allows::Fn("sender=", &Row));
}

use std::path::PathBuf;

use LibraryStore::Projection::Filter;

use crate::Support::Shared::Scratch::Fn as Scratch;
