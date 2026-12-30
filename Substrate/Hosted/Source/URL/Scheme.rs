//! # Hosted::URL::Scheme: extract and fold a URI scheme
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<String>`: trims surrounding whitespace and returns
//!   the ASCII-lowercased scheme before the first `:` when it matches `ALPHA *(
//!   ALPHA / DIGIT / "+" / "-" / "." )` and is longer than one character;
//!   `None` for a bare path, an empty scheme or a single-letter Windows drive
//!   prefix.
//!
//! ## Limits
//!
//! - Syntactic extraction only: does not validate the remainder of the URI.
//!   Scheme comparison is ASCII-case-insensitive, so `FILE:` and `file:` name
//!   the same scheme.

/// Extracts and ASCII-lowercases a syntactically valid URI scheme.
pub fn Fn(Text:&str) -> Option<String> {

	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	let Colon = Trimmed.find(':')?;

	if Colon == 0 {
		return None;
	}

	let Scheme = &Trimmed[..Colon];

	let mut Characters = Scheme.chars();

	if !Characters.next()?.is_ascii_alphabetic() {
		return None;
	}

	if !Characters.all(|Character| {
		Character.is_ascii_alphanumeric()

			|| matches!(Character, '+' | '-' | '.')
	}) {
		return None;
	}

	// A single letter followed by ':' is a Windows drive (`C:\...`), not a
	// URI scheme.
	if Scheme.len() == 1 {
		return None;
	}

	Some(Scheme.to_ascii_lowercase())
}
