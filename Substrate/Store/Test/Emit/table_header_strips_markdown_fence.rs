//! # LibraryStore::Test::Emit::table_header_strips_markdown_fence: table header strips markdown fence
//!
//! ## Contract
//!
//! - `Fn` pins the `table_header_strips_markdown_fence` case as authored.

#[test]
fn Fn() {
	let Text = Emit::Table_Header::Fn("Command", "Row", "Known");

	assert!(
		Text.starts_with("// # Surface::Command: the derived Command table\n"),
		"unexpected header: {Text}"
	);

	assert!(Text.contains("`Known(<Key>) -> bool`"), "{Text}");

	assert!(!Text.contains("```"), "fence leaked into header: {Text}");

	assert!(Text.ends_with('\n'), "header must end with one newline");
}

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
