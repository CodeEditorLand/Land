//! # Build::Build::Text: Build::Text

use super::Struct as Build;

impl Build {
	/// The rendered directives as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }
}
