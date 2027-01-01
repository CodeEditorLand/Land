//! # Projective::Render::Text::Expression_Lines: break an expression into lines
//!
//! ## Contract
//!
//! - `Fn(Text, Break_Pipe) -> Vec<(usize, String)>` MUST break one expression
//!   into `(level, text)` lines: after each `(` the next part starts a new line
//!   one level deeper; after each `,` the next part starts a new line at the
//!   current level; a `)` closes at the parent level. Quoted text is copied
//!   verbatim; a `//` comment runs to the end of its line unsplit; a source
//!   line break starts a new line at the current level.
//!
//! ## Limits
//!
//! - Breaks only on the listed delimiters.

/// The expression line breaker behind `When_Lines` and `Key_Lines`.
pub(in crate::Render) fn Fn(
	Text: &str,

	Break_Pipe: bool,
) -> Vec<(usize, String)> {
	let mut Lines: Vec<(usize, String)> = Vec::new();

	let mut Level = 0usize;

	let mut Current = String::new();

	let mut Quote: Option<char> = None;

	let mut Escaped = false;

	let mut Comment = false;

	let Flush = |Lines: &mut Vec<(usize, String)>,

	             Level: usize,

	             Current: &mut String| {
		let Trim = Current.trim().to_string();

		if !Trim.is_empty() {
			Lines.push((Level, Trim));
		}

		Current.clear();
	};

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		if Each == '\r' {
			continue;
		}

		if Each == '\n' {
			Comment = false;

			Flush(&mut Lines, Level, &mut Current);

			continue;
		}

		if Comment {
			Current.push(Each);

			continue;
		}

		if let Some(Open) = Quote {
			Current.push(Each);

			if Escaped {
				Escaped = false;
			} else if Each == '\\' {
				Escaped = true;
			} else if Each == Open {
				Quote = None;
			}

			continue;
		}

		if Each == '/' && Chars.peek() == Some(&'/') {
			Comment = true;

			Current.push('/');

			Current.push(Chars.next().unwrap_or('/'));

			continue;
		}

		match Each {
			'\'' | '"' | '`' => {
				Quote = Some(Each);

				Current.push(Each);
			},

			'(' => {
				Current.push('(');

				// An empty argument list stays inline: `negate()`.
				let mut Look = Chars.clone();

				while Look.peek().is_some_and(|Next| Next.is_whitespace()) {
					Look.next();
				}

				if Look.peek() == Some(&')') {
					Chars = Look;

					Chars.next();

					Current.push(')');
				} else {
					Flush(&mut Lines, Level, &mut Current);

					Level += 1;
				}
			},

			',' => {
				Current.push(',');

				Flush(&mut Lines, Level, &mut Current);
			},

			'|' if Break_Pipe => {
				Flush(&mut Lines, Level, &mut Current);

				Current.push('|');
			},

			')' => {
				Flush(&mut Lines, Level, &mut Current);

				Level = Level.saturating_sub(1);

				Current.push(')');
			},

			_ => Current.push(Each),
		}
	}

	Flush(&mut Lines, Level, &mut Current);

	Lines
}
