//! # Factory::Report::Manifest::Parse: parse rendered lines
//!
//! ## Contract
//!
//! - `Struct::Parse(<Text>) -> Result<Struct, String>`: parses a manifest from
//!   its rendered lines.
//!
//! ## Limits
//!
//! - A malformed line is refused naming the line.

use super::Struct;

impl Struct {
	/// Parse a manifest from its rendered lines.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			if Line.trim().is_empty() {
				continue;
			}

			Out.Push(
				super::super::Record::Struct::Parse(Line).ok_or_else(|| {
					format!("malformed expansion record `{Line}`")
				})?,
			);
		}

		Ok(Out)
	}
}
