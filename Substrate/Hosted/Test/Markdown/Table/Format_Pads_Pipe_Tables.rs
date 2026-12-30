//! # Hosted::Test::Markdown::Table::Format_Pads_Pipe_Tables: pipe table padding
//!
//! ## Contract
//!
//! - `Markdown::Table::Format::Fn` MUST pad every pipe-table cell to its column
//!   width and rebuild the delimiter row.

/// `Markdown::Table::Format::Fn` pads pipe tables to their column widths.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Table::Format::Fn(
			"| ID | Name |\n|---|---|\n| `a` | long value |\n"
		),

		"| ID  | Name       |\n| --- | ---------- |\n| `a` | long value |\n"
	);
}

use Hosted::Markdown;
