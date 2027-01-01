//! # Hosted::Test::Markdown::Table::Format_Leaves_Ragged_Row_As_Authored: ragged row
//!
//! ## Contract
//!
//! - `Markdown::Table::Format::Fn` MUST leave a ragged row as authored.

/// `Markdown::Table::Format::Fn` leaves a ragged row as authored.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Table::Format::Fn("| A | B |\n|---|---|\n| 1 | 2 | 3 |\n"),

		"| A   | B   |\n| --- | --- |\n| 1 | 2 | 3 |\n"
	);
}

use Hosted::Markdown;
