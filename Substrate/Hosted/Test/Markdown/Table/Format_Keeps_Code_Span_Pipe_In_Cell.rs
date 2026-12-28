//! # Hosted::Test::Markdown::Table::Format_Keeps_Code_Span_Pipe_In_Cell: code span bar
//!
//! ## Contract
//!
//! - `Markdown::Table::Format::Fn` MUST keep a bar inside a code span as part
//!   of the cell.

/// `Markdown::Table::Format::Fn` keeps a bar inside a code span in its cell.
#[test]
fn Fn() {

	let Out =
		Markdown::Table::Format::Fn("| A | B |\n|---|---|\n| `x|y` | z |\n");

	assert!(Out.contains("`x|y`"), "got: {Out}");

	assert_eq!(Out.lines().count(), 3);
}

use Hosted::Markdown;
