//! # LibraryStore::Derived::Row: one typed derived-knowledge record
//!
//! ## Contract
//!
//! - `Type` MUST carry the derivation `Kind`, the semantic identity `Key`, the
//!   typed `Values`, the producing `Provenance` and the optional 64-hex
//!   `Source_Digest`.
//! - `Validate` MUST refuse an empty key or provenance, a malformed source
//!   digest, an unnamed column and a duplicate column name.
//!
//! ## Limits
//!
//! - A row is a flat column record; relations are expressed by shared keys or
//!   text-list values, not nested objects.

/// One derived-knowledge row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
	/// The derivation kind that owns the row.
	pub Kind:Kind::Enum,

	/// The semantic identity of the row within its kind.
	pub Key:String,

	/// The typed columns of the row.
	pub Values:Vec<Column::Type>,

	/// The producing verb or binary (`Maintain.StateAuthority@...`).
	pub Provenance:String,

	/// SHA-256 of the derivation inputs, or empty when the derivation has
	/// none.
	pub Source_Digest:String,
}

impl Type {
	/// Validate identity, provenance, digest shape and unique column names.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Key.is_empty() {
			return Err(format!(
				"a derived `{}` row needs a key",
				self.Kind.Name()
			));
		}

		if self.Provenance.is_empty() {
			return Err(format!(
				"derived row `{}` needs a provenance",
				self.Key
			));
		}

		if !self.Source_Digest.is_empty()
			&& (self.Source_Digest.len() != 64
				|| !self
					.Source_Digest
					.bytes()
					.all(|Each| Each.is_ascii_hexdigit()))
		{
			return Err(format!(
				"derived row `{}` source digest must be 64 hex characters or empty",
				self.Key
			));
		}

		for (Index, Each) in self.Values.iter().enumerate() {
			if Each.Name.is_empty() {
				return Err(format!(
					"derived row `{}` has an unnamed column",
					self.Key
				));
			}

			if self.Values[..Index]
				.iter()
				.any(|Previous| Previous.Name == Each.Name)
			{
				return Err(format!(
					"derived row `{}` repeats column `{}`",
					self.Key, Each.Name
				));
			}
		}

		Ok(())
	}

	/// The typed column value named `Name`, if present.
	pub fn Column(&self, Name:&str) -> Option<&Value::Enum> {
		self.Values
			.iter()
			.find(|Each| Each.Name == Name)
			.map(|Each| &Each.Value)
	}

	/// The text column named `Name`, or the empty string when absent or not text.
	pub fn Column_Text(&self, Name:&str) -> String {
		match self.Column(Name) {
			Some(Value::Enum::Text(Text)) => Text.clone(),

			_ => String::new(),
		}
	}

	/// The unsigned column named `Name` as `usize`, or zero when absent or not unsigned.
	pub fn Column_Unsigned(&self, Name:&str) -> usize {
		match self.Column(Name) {
			Some(Value::Enum::Unsigned(Number)) => *Number as usize,

			_ => 0,
		}
	}

	/// The text-list column named `Name`, or an empty list when absent or not a list.
	pub fn Column_List(&self, Name:&str) -> Vec<String> {
		match self.Column(Name) {
			Some(Value::Enum::TextList(Items)) => Items.clone(),

			_ => Vec::new(),
		}
	}

	/// The flag column named `Name`, if present and a flag.
	pub fn Column_Flag(&self, Name:&str) -> Option<bool> {
		match self.Column(Name) {
			Some(Value::Enum::Flag(Flag)) => Some(*Flag),

			_ => None,
		}
	}
}

#[cfg(test)]
mod Tests {
	use super::Type;

	use crate::Derived::{Column, Kind, Value};

	fn Row() -> Type {
		Type {
			Kind:Kind::Enum::Protocol,

			Key:String::from("row-1"),

			Values:vec![
				Column::Type {
					Name:String::from("Text"),
					Value:Value::Enum::Text(String::from("hello")),
				},
				Column::Type {
					Name:String::from("Number"),
					Value:Value::Enum::Unsigned(42),
				},
				Column::Type {
					Name:String::from("Flag"),
					Value:Value::Enum::Flag(true),
				},
				Column::Type {
					Name:String::from("List"),
					Value:Value::Enum::TextList(vec![
						String::from("a"),
						String::from("b"),
					]),
				},
			],

			Provenance:String::from("Maintain.Test"),

			Source_Digest:String::new(),
		}
	}

	#[test]
	fn column_accessors_read_typed_values() {
		let Row = Row();

		assert_eq!(Row.Column_Text("Text"), "hello");
		assert_eq!(Row.Column_Text("Number"), "");
		assert_eq!(Row.Column_Text("Missing"), "");

		assert_eq!(Row.Column_Unsigned("Number"), 42);
		assert_eq!(Row.Column_Unsigned("Text"), 0);
		assert_eq!(Row.Column_Unsigned("Missing"), 0);

		assert_eq!(Row.Column_Flag("Flag"), Some(true));
		assert_eq!(Row.Column_Flag("Text"), None);
		assert_eq!(Row.Column_Flag("Missing"), None);

		assert_eq!(
			Row.Column_List("List"),
			vec![String::from("a"), String::from("b")]
		);
		assert!(Row.Column_List("Text").is_empty());
		assert!(Row.Column_List("Missing").is_empty());

		assert!(matches!(Row.Column("Text"), Some(Value::Enum::Text(_))));
		assert!(Row.Column("Missing").is_none());
	}
}

use super::{Column, Kind, Value};
