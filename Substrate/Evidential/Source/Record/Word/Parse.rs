//! # Evidential::Record::Word::Parse: a record word from its spelling

use super::Enum::Enum;

impl Enum {
	/// Parse a record word from its own lowercase spelling.
	pub fn Parse(Name:&str) -> Option<Self> {
		Self::All().into_iter().find(|Each| Each.Name() == Name)
	}
}
