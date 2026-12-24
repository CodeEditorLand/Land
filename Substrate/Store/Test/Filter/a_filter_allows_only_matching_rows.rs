//! # LibraryStore::Test::Filter::a_filter_allows_only_matching_rows: a filter allows only matching rows
//!
//! ## Contract
//!
//! - `Fn` pins the `a_filter_allows_only_matching_rows` case as authored.

use std::path::PathBuf;
use LibraryStore::Projection::Filter;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let At = Scratch("allows");

	Filter::Write(
		&At,
		&[Filter::Type {
			Expr:"sender=alice && draft!=true".to_string(),
			ID:"Message/Owner".to_string(),
			Table:"Message".to_string(),
		}],
	)
	.expect("write filter");

	let Alice = serde_json::json!({ "draft": false, "sender": "alice" });

	let Bob = serde_json::json!({ "draft": false, "sender": "bob" });

	let Draft = serde_json::json!({ "draft": true, "sender": "alice" });

	assert!(Filter::Permits::Fn(&At, "Message", &Alice).expect("permits"));

	assert!(!Filter::Permits::Fn(&At, "Message", &Bob).expect("permits"));

	assert!(!Filter::Permits::Fn(&At, "Message", &Draft).expect("permits"));

	assert!(Filter::Permits::Fn(&At, "Other", &Bob).expect("no filters allow"));

	let _ = std::fs::remove_file(&At);
}
