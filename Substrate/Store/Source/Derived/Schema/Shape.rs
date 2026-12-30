//! # LibraryStore::Derived::Schema::Shape: the closed set of column value shapes
//!
//! ## Contract
//!
//! - `Enum` MUST stay the closed set of declared column shapes: `Text`, `Flag`,
//!   `Unsigned` and `TextList`, mirroring `Derived::Value::Enum`.
//! - `Of` and `Of_View` MUST map an owned or borrowed column value to its
//!   shape; `Name` MUST name the shape in validation messages.
//!
//! ## Limits
//!
//! - Shapes only; values and encoding live in `Derived::Value` and
//!   `Derived::Codec`.

/// One declared column shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// One text value.
	Text,

	/// One boolean flag.
	Flag,

	/// One unsigned 64-bit count.
	Unsigned,

	/// An ordered list of text values.
	TextList,
}

/// The shape of one column value.
pub fn Of(Each:&Value::Enum) -> Enum {
	match Each {
		Value::Enum::Text(_) => Enum::Text,

		Value::Enum::Flag(_) => Enum::Flag,

		Value::Enum::Unsigned(_) => Enum::Unsigned,

		Value::Enum::TextList(_) => Enum::TextList,
	}
}

/// The shape of one borrowed column value.
pub fn Of_View(Each:&Codec::Value_View<'_>) -> Enum {
	match Each {
		Codec::Value_View::Text(_) => Enum::Text,

		Codec::Value_View::Flag(_) => Enum::Flag,

		Codec::Value_View::Unsigned(_) => Enum::Unsigned,

		Codec::Value_View::TextList(_) => Enum::TextList,
	}
}

/// The stable name of one shape.
pub fn Name(Shape:Enum) -> &'static str {
	match Shape {
		Enum::Text => "Text",

		Enum::Flag => "Flag",

		Enum::Unsigned => "Unsigned",

		Enum::TextList => "TextList",
	}
}

use super::super::{Codec, Value};
