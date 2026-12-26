//! # Hosted::Test::Behavior::Markdown::Format_Closes_Whitespace_Only_Child: whitespace-only markup child
//!
//! ## Contract
//!
//! - `Markdown::Table::Format::Fn` MUST close an element whose only child is
//!   whitespace-only text.

/// `Markdown::Table::Format::Fn` closes an element whose only child is
/// whitespace-only text.
#[test]
fn Fn() {

	assert_eq!(
		Markdown::Table::Format::Fn("<table><tr><td> </td></tr></table>"),

		concat!(
			"<table>\n",

			"\t<tr>\n",

			"\t\t<td>\n",

			"\t\t</td>\n",

			"\t</tr>\n",

			"</table>"
		)
	);
}

use Hosted::Markdown;
