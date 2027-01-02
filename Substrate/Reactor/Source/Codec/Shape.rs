//! # Reactor::Codec::Shape: structural shape of one type text
//!
//! ## Contract
//!
//! - `Shape::Parse` (alias `From_Type`) turns type text into a normalized
//!   shape; it is total and never panics.
//! - `Shape::Validate` / `Validate_At` validate a JSON value against the shape
//!   and report a `CodecError` with the path where the value failed.
//! - `Shape::Describe` (and `Display`) renders stable text; `Accepts_JSON` is
//!   the boolean form of `Validate`.
//! - `Unknown_Count`, `Named_Ref_Count` and `Named_Refs` summarize how much of
//!   a shape is opaque metadata rather than a structural predicate.
//!
//! ## Limits
//!
//! - Structural validators only; see `Reactor::Codec` for the exact accepted
//!   grammar and permissive variants.

use serde_json::Value;

use super::CodecError;

#[path = "Shape/Parse.rs"]
mod Parse;

#[path = "Shape/Describe.rs"]
mod Describe;

#[path = "Shape/Validate.rs"]
mod Validate;

#[path = "Shape/Analyze.rs"]
mod Analyze;

/// A structural, JSON-validating approximation of one TypeScript-ish type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
	/// Accepts every JSON value.
	Any,

	/// Accepts every JSON value; an unknown or unparsed type.
	Unknown,

	/// Accepts no value.
	Never,

	/// Accepts only JSON `null`.
	Null,

	/// Accepts JSON `null` (JSON has no `undefined`).
	Undefined,

	/// Accepts JSON `null`; the result shape of a `void` return.
	Void,

	/// Accepts JSON booleans.
	Boolean,

	/// Accepts JSON numbers.
	Number,

	/// Accepts JSON strings.
	String,

	/// Accepts exactly the given string literal.
	LiteralString(String),

	/// Accepts a JSON number equal to the given decimal literal text.
	LiteralNumber(String),

	/// Accepts exactly the given boolean literal.
	LiteralBoolean(bool),

	/// Accepts a JSON array whose every element matches the inner shape.
	Array(Box<Shape>),

	/// Accepts a JSON array of exactly these element shapes, in order.
	Tuple(Vec<Shape>),

	/// Accepts a value matching at least one member; empty unions reject all.
	Union(Vec<Shape>),

	/// Accepts a value matching every member; empty intersections accept all.
	Intersection(Vec<Shape>),

	/// Accepts a JSON object with these fields `(name, shape, optional)`.
	///
	/// Required fields must be present; present fields must validate; extra
	/// fields not listed here are allowed.
	Object(Vec<(String, Shape, bool)>),

	/// Accepts a JSON object whose every value matches the inner shape.
	Record(Box<Shape>),

	/// Metadata only: function parameter shapes and return shape; accepts any
	/// JSON value.
	Function(Vec<Shape>, Box<Shape>),

	/// Metadata only: a `Thenable<T>`; accepts any JSON value.
	Thenable(Box<Shape>),

	/// Metadata only: a `Promise<T>`; accepts any JSON value.
	Promise(Box<Shape>),

	/// Metadata only: a `Disposable`; accepts any JSON value.
	Disposable,

	/// Metadata only: a named reference (`Uri`, `T`, `Partial<X>`, `Map<K, V>`)
	/// kept verbatim; accepts any JSON value.
	UnknownNamed(String),
}

impl Shape {
	/// Parse type text into a shape without panicking.
	pub fn Parse(Text: &str) -> Self { Parse::Parse::Fn(Text) }

	/// Alias for [`Shape::Parse`].
	pub fn From_Type(Text: &str) -> Self { Self::Parse(Text) }

	/// Render the stable text form of this shape.
	pub fn Describe(&self) -> String { Describe::Describe(self) }

	/// Validate a JSON value at the root path.
	pub fn Validate(&self, Value: &Value) -> Result<(), CodecError> {
		Validate::Validate(self, Value)
	}

	/// Validate a JSON value at an existing path prefix.
	pub fn Validate_At(
		&self,

		Value: &Value,

		Path: &[String],
	) -> Result<(), CodecError> {
		Validate::Validate_At(self, Value, Path)
	}

	/// Whether the value passes validation.
	pub fn Accepts_JSON(&self, Value: &Value) -> bool {
		self.Validate(Value).is_ok()
	}

	/// Number of `Unknown` nodes anywhere in this shape.
	pub fn Unknown_Count(&self) -> usize { Analyze::Unknown_Count(self) }

	/// Number of `UnknownNamed` nodes anywhere in this shape.
	pub fn Named_Ref_Count(&self) -> usize { Analyze::Named_Ref_Count(self) }

	/// Sorted, duplicate-free names of every `UnknownNamed` reference.
	pub fn Named_Refs(&self) -> Vec<String> { Analyze::Named_Refs(self) }
}

impl std::fmt::Display for Shape {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Describe())
	}
}
