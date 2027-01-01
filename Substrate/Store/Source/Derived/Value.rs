//! # LibraryStore::Derived::Value: one typed column value, never a JSON blob
//!
//! ## Contract
//!
//! - `DerivedValueEnum` MUST stay the closed set of column value shapes: `Text`, `Flag`,
//!   `Unsigned` and `TextList`.
//! - `Index_Keys` MUST return the sorted index keys a value contributes to: one
//!   key for a scalar and one key per list item for a text list.
//!
//! ## Limits
//!
//! - No nested objects, floating point or null; a derivation that needs a
//!   richer shape publishes more columns or more rows.

/// One typed column value of a derived row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivedValueEnum {

	/// One text value.
	Text(String),

	/// One boolean flag.
	Flag(bool),

	/// One unsigned 64-bit count.
	Unsigned(u64),

	/// An ordered list of text values.
	TextList(Vec<String>),
}

/// The index keys a value contributes to.
pub fn Index_Keys(Value:&DerivedValueEnum) -> Vec<String> {

	match Value {
		DerivedValueEnum::Text(Text) => vec![Text.clone()],

		DerivedValueEnum::Flag(Flag) => vec![Flag.to_string()],

		DerivedValueEnum::Unsigned(Number) => vec![Number.to_string()],

		DerivedValueEnum::TextList(Items) => Items.clone(),
	}
}
