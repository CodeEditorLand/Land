//! # Hosted::Text: canonical text composition and source splicing
//!
//! ## Contract
//!
//! - Declares the leaves: `Join` (join parts with one separator), `Splice`
//!   (apply sorted byte edits) and `ReplaceCaseInsensitive` (case-insensitive
//!   replacement).
//! - Owns the `Builder` accumulator: `Builder::New()`,
//!   `Builder::Text(<Value>)`, `Builder::Line(<Value>)`,
//!   `Builder::Char(<Value>)` and `Builder::Finish() -> String`.
//! - `MUST` refuse overlapping or out-of-range splice spans (mechanism:
//!   `Splice::Fn`).
//!
//! ## Limits
//!
//! - `Splice` expects edits sorted by start; callers sort before calling.
//! - No formatting or parsing of the text is performed.
//!
//! Schema index: `Text` declares its child modules and owns `Builder`.

pub mod Join;

pub mod ReplaceCaseInsensitive;

pub mod Splice;

/// Accumulates text through one canonical interface.
#[derive(Default)]
pub struct Builder {

	Parts:Vec<String>,
}

impl Builder {

	/// An empty builder.
	pub fn New() -> Self { Self::default() }

	/// Appends one text fragment.
	pub fn Text(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}

	/// Appends one text fragment followed by a newline.
	pub fn Line(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(format!("{Value}\n"));

		self
	}

	/// Appends one character.
	pub fn Char(&mut self, Value:char) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}

	/// Consumes the builder and returns the accumulated text.
	pub fn Finish(self) -> String { self.Parts.join("") }
}
