//! # Build::Build::Text: Build::Text

impl Build {

	/// The rendered directives as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }
}

use super::BuildBuild as Build;
