//! # LibraryStore::Test::Hook::attached_orders_by_order_then_id: attached orders by order then id
//!
//! ## Contract
//!
//! - `Fn` pins the `attached_orders_by_order_then_id` case as authored.

#[test]
fn Fn() {
	let At = Scratch("order");

	Hook::Write(&At, &[Row("B", 2), Row("A", 1)]).expect("write hooks");

	let Rows = Hook::Attached::Fn(&At, "Host_Entry", "After").expect("attached");

	let IDs:Vec<&str> = Rows.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(IDs, vec!["A", "B"]);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Hook;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Flow::Hook::Row::Fn as Row;
