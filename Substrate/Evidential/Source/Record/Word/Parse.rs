//! # Evidential::Record::Word::Parse: a record word from its spelling

impl RecordWord {
	/// Parse a record word from its own lowercase spelling.
	pub fn Parse(Name: &str) -> Option<Self> {
		Self::From_Str(Name)
	}
}

use super::Enum::RecordWord;
