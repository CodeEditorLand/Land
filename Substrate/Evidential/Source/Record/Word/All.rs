//! # Evidential::Record::Word::All: every record word, in vocabulary order

impl RecordWord {
	/// Every record word.
	pub fn All() -> [RecordWord; RecordWord::ALL.len()] {
		RecordWord::ALL.try_into().unwrap()
	}
}

use super::Enum::RecordWord;
