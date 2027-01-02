//! # LibraryStore::Test::Emit::table_header_strips_markdown_fence: table header strips markdown fence
//!
//! ## Contract
//!
//! - `Fn` pins the `//!` module-doc header and `Fragment::Fn` the plain `//`
//!   include!d fragment header, both fenced-prose derived.

#[test]
fn Fn() {
	let Text = Emit::Table_Header::Fn("Command", "Row", "Known");

	assert!(
		Text.starts_with("//! # Surface::Command: the derived Command table\n"),
		"unexpected header: {Text}"
	);

	assert!(Text.contains("`Known(<Key>) -> bool`"), "{Text}");

	assert!(!Text.contains("```"), "fence leaked into header: {Text}");

	assert!(Text.ends_with('\n'), "header must end with one newline");

	let Fragment = Emit::Table_Header::Fragment::Fn("Freeze", "Row", "Known");

	assert!(
		Fragment
			.starts_with("// # Surface::Freeze: the derived Freeze table\n"),
		"unexpected fragment header: {Fragment}"
	);

	assert!(
		!Fragment.contains("//!"),
		"inner doc comment leaked into include fragment: {Fragment}"
	);
}

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};
