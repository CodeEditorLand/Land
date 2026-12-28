//! # Factory::Tree::StripInner: strip crate-root inner attributes
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String`: removes the leading inner attributes and inner
//!   doc comments from a crate root file: `include!` cannot introduce them, so
//!   the stub carries them.
//! - `MUST` remove `//!` line doc comments, `/*! ... */` block doc comments
//!   (nesting respected) and `#![...]` inner attributes, including the spaced
//!   `# ! [ ... ]` form a re-rendered token stream produces.
//!
//! ## Limits
//!
//! - Private to `Tree`; stops at the first non-inner token.

/// Remove the leading inner attributes and inner doc comments from a crate
/// root file: `include!` cannot introduce them, so the stub carries them.
pub(super) fn Fn(Source:&str) -> String {

	let Bytes = Source.as_bytes();

	let mut Index = 0usize;

	loop {
		while Index < Bytes.len()

			&& matches!(Bytes[Index], b' ' | b'\t' | b'\r' | b'\n')

		{
			Index += 1;
		}

		if Source[Index..].starts_with("//!") {
			while Index < Bytes.len() && Bytes[Index] != b'\n' {
				Index += 1;
			}

			continue;
		}

		if Source[Index..].starts_with("/*!") {
			let mut Depth = 0usize;

			while Index < Bytes.len() {
				if Source[Index..].starts_with("/*") {
					Depth += 1;

					Index += 2;

					continue;
				}

				if Source[Index..].starts_with("*/") {
					Depth -= 1;

					Index += 2;

					if Depth == 0 {
						break;
					}

					continue;
				}

				Index += Source[Index..]
					.chars()
					.next()
					.map(char::len_utf8)
					.unwrap_or(1);
			}

			continue;
		}

		// An inner attribute opener, tolerating the spaces a re-rendered
		// token stream puts between `#`, `!` and `[`.
		let mut Opener = Index;

		if Bytes.get(Opener) == Some(&b'#') {
			Opener += 1;

			while Opener < Bytes.len()

				&& matches!(Bytes[Opener], b' ' | b'\t' | b'\r' | b'\n')

			{
				Opener += 1;
			}

			if Bytes.get(Opener) == Some(&b'!') {
				Opener += 1;

				while Opener < Bytes.len()

					&& matches!(Bytes[Opener], b' ' | b'\t' | b'\r' | b'\n')

				{
					Opener += 1;
				}

				if Bytes.get(Opener) == Some(&b'[') {
					Index = Opener;

					let mut Depth = 0usize;

					let mut In_String = false;

					let mut Escaped = false;

					while Index < Bytes.len() {
						let Byte = Bytes[Index];

						if In_String {
							if Escaped {
								Escaped = false;
							} else if Byte == b'\\' {
								Escaped = true;
							} else if Byte == b'"' {
								In_String = false;
							}

							Index += 1;

							continue;
						}

						match Byte {
							b'"' => {
								In_String = true;

								Index += 1;
							},

							b'[' => {
								Depth += 1;

								Index += 1;
							},

							b']' => {
								Depth -= 1;

								Index += 1;

								if Depth == 0 {
									break;
								}
							},

							_ => Index += 1,
						}
					}

					continue;
				}
			}
		}

		break;
	}

	Source[Index..].to_string()
}
