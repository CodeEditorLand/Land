//! # Factory::Tree::StripInner: strip crate-root inner attributes
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String`: removes the leading inner attributes and inner
//!   doc comments from a crate root file: `include!` cannot introduce them, so
//!   the stub carries them.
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

		if Source[Index..].starts_with("#![") {
			let mut Depth = 0usize;

			while Index < Bytes.len() {
				match Bytes[Index] {
					b'[' => Depth += 1,

					b']' => {
						Depth -= 1;

						Index += 1;

						match Depth == 0 {
							true => break,

							false => continue,
						}
					},

					_ => {},
				}

				Index += 1;
			}

			continue;
		}

		break;
	}

	Source[Index..].to_string()
}
