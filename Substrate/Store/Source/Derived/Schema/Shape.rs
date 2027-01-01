//! # LibraryStore::Derived::Schema::Shape: the closed set of column value shapes
//!
//! ## Contract
//!
//! - `SchemaShapeEnum` MUST stay the closed set of declared column shapes:
//!   `Text`, `Flag`, `Unsigned` and `TextList`, mirroring
//!   `Derived::Value::DerivedValueEnum`.
//! - `Of` and `Of_View` MUST map an owned or borrowed column value to its
//!   shape; `Name` MUST name the shape in validation messages.
//!
//! ## Limits
//!
//! - Shapes only; values and encoding live in `Derived::Value` and
//!   `Derived::Codec`.

/// One declared column shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaShapeEnum {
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
pub fn Of(Each: &Value::DerivedValueEnum) -> SchemaShapeEnum {
	match Each {
		Value::DerivedValueEnum::Text(_) => SchemaShapeEnum::Text,

		Value::DerivedValueEnum::Flag(_) => SchemaShapeEnum::Flag,

		Value::DerivedValueEnum::Unsigned(_) => SchemaShapeEnum::Unsigned,

		Value::DerivedValueEnum::TextList(_) => SchemaShapeEnum::TextList,
	}
}

/// The shape of one borrowed column value.
pub fn Of_View(Each: &Codec::Value_View<'_>) -> SchemaShapeEnum {
	match Each {
		Codec::Value_View::Text(_) => SchemaShapeEnum::Text,

		Codec::Value_View::Flag(_) => SchemaShapeEnum::Flag,

		Codec::Value_View::Unsigned(_) => SchemaShapeEnum::Unsigned,

		Codec::Value_View::TextList(_) => SchemaShapeEnum::TextList,
	}
}

/// The stable name of one shape.
pub fn Name(Shape: SchemaShapeEnum) -> &'static str {
	match Shape {
		SchemaShapeEnum::Text => "Text",

		SchemaShapeEnum::Flag => "Flag",

		SchemaShapeEnum::Unsigned => "Unsigned",

		SchemaShapeEnum::TextList => "TextList",
	}
}

use super::super::{Codec, Value};
