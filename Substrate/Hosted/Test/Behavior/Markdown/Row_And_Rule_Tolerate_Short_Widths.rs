//! # Hosted::Test::Behavior::Markdown::Row_And_Rule_Tolerate_Short_Widths: short width tolerance
//!
//! ## Contract
//!
//! - `Markdown::Table::Row` and `Markdown::Table::Rule` MUST not panic when
//!   fewer widths than cells/alignments are supplied.

/// `Markdown::Table::Row` and `Markdown::Table::Rule` tolerate short width
/// lists.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Table::Row::Fn(&["a".to_string(), "b".to_string()], &[5]),

		"| a     | b |"
	);

	assert_eq!(
		Markdown::Table::Rule::Fn(
			&[
				Markdown::Table::Align::TableAlign::Plain,

				Markdown::Table::Align::TableAlign::Center
			],

			&[5]
		),

		"| ----- | :-: |"
	);
}

use Hosted::Markdown;
