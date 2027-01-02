//! # Evidential::Record::Word::Name: the lowercase spelling of one record

impl RecordWord {
	/// The record's own spelling: one lowercase word.
	pub fn Name(&self) -> &'static str {
		(*self).As_Str()
	}
}

use super::Enum::RecordWord;
