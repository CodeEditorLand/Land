//! # Projective::Render::Text::Plain: escape one prose cell
//!
//! ## Contract
//!
//! - `Fn(Text) -> String` MUST escape one prose cell for a Markdown table: `<`
//!   becomes an entity, a real entity reference is neutralised, Markdown inline
//!   punctuation is backslash-escaped, and `|` is escaped for the table cell
//!   boundary. Bare `&&` stays readable.
//!
//! ## Limits
//!
//! - Character-level escaping only.

/// Escape one prose cell for a Markdown table: `<` becomes an entity (a
/// placeholder like `<X>` must render, not vanish as a tag), a real entity
/// reference is neutralised, Markdown inline punctuation is backslash-escaped,
/// and `|` is escaped for the table cell boundary. Bare `&&` stays readable.
pub(in crate::Render) fn Fn(Text:&str) -> String {

	let mut Out = Hosted::Text::Builder::Struct::New();

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		match Each {
			'&' => {
				let mut Look = Chars.clone();

				if if Look.peek() == Some(&'#') {
					Look.next();

					let mut Digits = 0;

					while Look.peek().is_some_and(|Next| Next.is_ascii_digit())

					{
						Look.next();

						Digits += 1;
					}

					Digits > 0 && Look.peek() == Some(&';')
				} else {
					let mut Letters = 0;

					while Look
						.peek()
						.is_some_and(|Next| Next.is_ascii_alphanumeric())

					{
						Look.next();

						Letters += 1;
					}

					Letters > 0 && Look.peek() == Some(&';')
				} {
					Out.Text("&amp;");
				} else {
					Out.Char('&');
				}
			},

			'<' => {
				Out.Text("&lt;");
			},

			'|' => {
				Out.Text("\\|");
			},

			'\\' => {
				Out.Text("\\\\");
			},

			'*' | '`' | '~' => {
				Out.Char('\\');

				Out.Char(Each);
			},

			_ => {
				Out.Char(Each);
			},
		}
	}

	Out.Finish()
}
