//! # Projective::Render::Text::Plain: escape one prose cell
//!
//! ## Contract
//!
//! - `Fn(Text) -> String` MUST escape one prose cell for a Markdown table: HTML
//!   prose escaping (`<` and entity-leading `&`) is delegated to
//!   `Hosted::HTML::Escaping::Escape::Fn`, Markdown inline punctuation is
//!   backslash-escaped, and `|` is escaped for the table cell boundary. Bare
//!   `&&` stays readable.
//!
//! ## Limits
//!
//! - Character-level escaping only.

/// Escape one prose cell for a Markdown table: `<` becomes an entity (a
/// placeholder like `<X>` must render, not vanish as a tag), a real entity
/// reference is neutralised, Markdown inline punctuation is backslash-escaped,
/// and `|` is escaped for the table cell boundary. Bare `&&` stays readable.
pub(in crate::Render) fn Fn(Text: &str) -> String {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	let mut Plain = String::new();

	for Each in Text.chars() {
		match Each {
			'|' => {
				Flush(&mut Out, &mut Plain);

				Out.Text("\\|");
			},

			'\\' => {
				Flush(&mut Out, &mut Plain);

				Out.Text("\\\\");
			},

			'*' | '`' | '~' => {
				Flush(&mut Out, &mut Plain);

				Out.Char('\\');

				Out.Char(Each);
			},

			_ => Plain.push(Each),
		}
	}

	Flush(&mut Out, &mut Plain);

	Out.Finish()
}

/// Append the accumulated plain run through the canonical HTML prose escaper.
fn Flush(Out: &mut Hosted::Text::Builder::TextBuilderRow, Plain: &mut String) {
	if !Plain.is_empty() {
		Out.Text(&Hosted::HTML::Escaping::Escape::Fn(Plain.as_str()));

		Plain.clear();
	}
}
