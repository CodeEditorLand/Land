//! # Factory::Report::Record::Parse: parse one record line
//!
//! ## Contract
//!
//! - `Struct::Parse(<Text>) -> Option<Struct>`: parses one record from its
//!   tab-separated line.
//!
//! ## Limits
//!
//! - Requires exactly eight fields and a valid word and ID.

impl Struct {

	/// Parse one record from its tab-separated line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		if Parts.len() != 8 {
			return None;
		}

		let Word = Evidential::Record::Word::Enum::Enum::Parse(Parts[0])?;

		let ID = Parts[2].parse::<u16>().ok()?;

		let Out = Self::New(
			Word, Parts[1], ID, Parts[3], Parts[4], Parts[5], Parts[6],

			Parts[7],
		);

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::Struct;
