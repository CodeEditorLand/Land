//! # Pulse::Record::Entry::Text: render one entry
//!
//! ## Contract
//!
//! - `Text() -> String` MUST render the entry on the shared tab grammar.
//!
//! ## Limits
//!
//! - Delegates to `Evidential::Record::Text::Fn`.

impl super::Struct {

	/// Render the entry on the shared tab grammar.
	pub fn Text(&self) -> String {
		let Field:Vec<&str> = self.Field.iter().map(String::as_str).collect();

		Evidential::Record::Text::Fn(self.Word, &Field)
	}
}
