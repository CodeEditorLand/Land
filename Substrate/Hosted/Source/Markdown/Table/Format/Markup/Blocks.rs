//! # Hosted::Markdown::Table::Format::Markup::Blocks: re-render markup tables
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the text with every `<table>` block re-rendered.
//!
//! ## Limits
//!
//! - Does not reflow a `<table>` block with no closing `</table>`.

/// The text with every `<table>` block re-rendered.
pub(in crate::Markdown::Table::Format) fn Fn(Text: &str) -> String {
	let mut Out = crate::Text::Builder::TextBuilderRow::New();

	let mut At = 0usize;

	while let Some(Start) = super::super::Text::Find::Fn(Text, At, "<table") {
		let After = Start + 6;

		let Named = match Text[After..].chars().next() {
			Some(Each) => !(Each.is_alphanumeric() || Each == '_'),

			None => true,
		};

		if !Named {
			Out.Text(&Text[At..After]);

			At = After;

			continue;
		}

		let Stop = match super::super::Text::Find::Fn(Text, After, "</table>") {
			Some(End) => End + "</table>".len(),

			None => break,
		};

		Out.Text(&Text[At..Start]);

		match super::super::Parse::Parse::Fn(&Text[Start..Stop]) {
			Some(Root) => {
				Out.Text(&crate::Line::Join::Fn(&super::Render::Fn(&Root, 0)));
			},

			None => {
				Out.Text(&Text[Start..Stop]);
			},
		}

		At = Stop;
	}

	Out.Text(&Text[At..]);

	Out.Finish()
}
