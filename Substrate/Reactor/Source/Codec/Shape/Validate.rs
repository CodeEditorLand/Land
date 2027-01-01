//! # Reactor::Codec::Shape::Validate: JSON validation against a shape
//!
//! ## Contract
//!
//! - `Any`, `Unknown`, `Function`, `Thenable`, `Promise`, `Disposable` and
//!   `UnknownNamed` accept every JSON value.
//! - `Never` rejects every value; `Null`, `Undefined` and `Void` accept only
//!   `null`; `Boolean`, `Number` and `String` accept only their JSON kind.
//! - Literal shapes compare by value (`LiteralNumber` compares numerically, so
//!   `1` and `1.0` both match `1`).
//! - Arrays validate elements in index order; tuples require the exact length
//!   and validate elements in index order; unions accept when any member
//!   accepts; intersections require every member; objects require non-optional
//!   fields and validate present fields while allowing extra fields; records
//!   validate every value in sorted key order.
//! - The first failure is returned with its path; errors are deterministic.
//! - Validation nesting deeper than `MAX_DEPTH` is a structured error, never a
//!   stack overflow.
//!
//! ## Limits
//!
//! - No coercion: `"1"` is not a `Number`, `null` is not a missing optional
//!   field when explicitly present, and numbers have no range checks.
//! - Union errors report only the union shape, not each member's failure.

use serde_json::Value;

use super::{
	super::{CodecError, MAX_DEPTH},
	Shape,
};

/// Validate a JSON value at the root path.
pub fn Validate(Shape:&Shape, Value:&Value) -> Result<(), CodecError> {

	let mut Path:Vec<String> = Vec::new();

	Validate_Inner(Shape, Value, &mut Path, 0)
}

/// Validate a JSON value at an existing path prefix.
pub fn Validate_At(
	Shape:&Shape,

	Value:&Value,

	Path:&[String],
) -> Result<(), CodecError> {

	let mut Path = Path.to_vec();

	Validate_Inner(Shape, Value, &mut Path, 0)
}

/// Depth-capped validation walk.
fn Validate_Inner(
	This:&Shape,

	Value:&Value,

	Path:&mut Vec<String>,

	Depth:usize,
) -> Result<(), CodecError> {

	if Depth > MAX_DEPTH {
		return Err(CodecError::new(
			Path,

			&format!("nesting <= {MAX_DEPTH}"),

			"nesting > cap",

			&format!(
				"shape nesting exceeds validation depth cap of {MAX_DEPTH}"
			),
		));
	}

	match This {
		Shape::Any
		| Shape::Unknown
		| Shape::Function(..)

		| Shape::Thenable(_)

		| Shape::Promise(_)

		| Shape::Disposable
		| Shape::UnknownNamed(_) => Ok(()),

		Shape::Never => {
			Err(CodecError::new(
				Path,

				"never",

				&Actual_Of(Value),

				"no value satisfies never",
			))
		},

		Shape::Null => {
			if Value.is_null() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "null", Value))
			}
		},

		Shape::Undefined => {
			if Value.is_null() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "undefined", Value))
			}
		},

		Shape::Void => {
			if Value.is_null() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "void", Value))
			}
		},

		Shape::Boolean => {
			if Value.is_boolean() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "boolean", Value))
			}
		},

		Shape::Number => {
			if Value.is_number() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "number", Value))
			}
		},

		Shape::String => {
			if Value.is_string() {
				Ok(())
			} else {
				Err(Type_Mismatch(Path, "string", Value))
			}
		},

		Shape::LiteralString(Expected) => {
			match Value.as_str() {
				Some(Actual) if Actual == Expected => Ok(()),

				_ => Err(Type_Mismatch(Path, &This.Describe(), Value)),
			}
		},

		Shape::LiteralNumber(Expected) => {
			match (super::Parse::Parse_Number_Literal(Expected), Value.as_f64())

			{
				(Some(Wanted), Some(Actual)) if Wanted == Actual => Ok(()),

				_ => Err(Type_Mismatch(Path, &This.Describe(), Value)),
			}
		},

		Shape::LiteralBoolean(Expected) => {
			match Value.as_bool() {
				Some(Actual) if Actual == *Expected => Ok(()),

				_ => Err(Type_Mismatch(Path, &This.Describe(), Value)),
			}
		},

		Shape::Array(Element) => {
			let Some(Items) = Value.as_array() else {
				return Err(Type_Mismatch(Path, &This.Describe(), Value));
			};

			for (Index, Item) in Items.iter().enumerate() {
				Path.push(format!("[{Index}]"));

				let Result = Validate_Inner(Element, Item, Path, Depth + 1);

				Path.pop();

				Result?;
			}

			Ok(())
		},

		Shape::Tuple(Elements) => {
			let Some(Items) = Value.as_array() else {
				return Err(Type_Mismatch(Path, &This.Describe(), Value));
			};

			if Items.len() != Elements.len() {
				return Err(CodecError::new(
					Path,

					&This.Describe(),

					&format!("array of length {}", Items.len()),

					&format!(
						"tuple length mismatch: expected {}, got {}",

						Elements.len(),

						Items.len()
					),
				));
			}

			for (Index, (Element, Item)) in
				Elements.iter().zip(Items.iter()).enumerate()

			{
				Path.push(format!("[{Index}]"));

				let Result = Validate_Inner(Element, Item, Path, Depth + 1);

				Path.pop();

				Result?;
			}

			Ok(())
		},

		Shape::Union(Members) => {
			if Members.is_empty() {
				return Err(CodecError::new(
					Path,

					&This.Describe(),

					&Actual_Of(Value),

					"empty union accepts no value",
				));
			}

			for Member in Members {
				let mut Probe = Path.clone();

				if Validate_Inner(Member, Value, &mut Probe, Depth + 1).is_ok()

				{
					return Ok(());
				}
			}

			Err(CodecError::new(
				Path,

				&This.Describe(),

				&Actual_Of(Value),

				"value did not match any union member",
			))
		},

		Shape::Intersection(Members) => {
			for Member in Members {
				Validate_Inner(Member, Value, Path, Depth + 1)?;
			}

			Ok(())
		},

		Shape::Object(Fields) => {
			let Some(Map) = Value.as_object() else {
				return Err(Type_Mismatch(Path, &This.Describe(), Value));
			};

			for (Name, Field_Shape, Optional) in Fields {
				match Map.get(Name) {
					Some(Field_Value) => {
						Path.push(Name.clone());

						let Result = Validate_Inner(
							Field_Shape,

							Field_Value,

							Path,

							Depth + 1,
						);

						Path.pop();

						Result?;
					},

					None if *Optional => {},

					None => {
						let mut Missing_Path = Path.clone();

						Missing_Path.push(Name.clone());

						return Err(CodecError::new(
							&Missing_Path,

							&Field_Shape.Describe(),

							"missing",

							&format!("missing required field \"{Name}\""),
						));
					},
				}
			}

			Ok(())
		},

		Shape::Record(Value_Shape) => {
			let Some(Map) = Value.as_object() else {
				return Err(Type_Mismatch(Path, &This.Describe(), Value));
			};

			let mut Keys:Vec<&String> = Map.keys().collect();

			Keys.sort();

			for Key in Keys {
				if let Some(Field_Value) = Map.get(Key) {
					Path.push(Key.clone());

					let Result = Validate_Inner(
						Value_Shape,

						Field_Value,

						Path,

						Depth + 1,
					);

					Path.pop();

					Result?;
				}
			}

			Ok(())
		},
	}
}

/// Build a kind mismatch error at `Path`.
fn Type_Mismatch(Path:&[String], Expected:&str, Value:&Value) -> CodecError {

	CodecError::new(
		Path,

		Expected,

		&Actual_Of(Value),

		&format!("expected {Expected}"),
	)
}

/// Short deterministic description of a JSON value.
fn Actual_Of(Value:&Value) -> String {

	match Value {
		Value::Null => "null".to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Number(Number) => Number.to_string(),

		Value::String(Text) => Quote_Short(Text),

		Value::Array(_) => "array".to_string(),

		Value::Object(_) => "object".to_string(),
	}
}

/// Quote a string value for diagnostics, truncating long text.
fn Quote_Short(Text:&str) -> String {

	let mut Out = String::new();

	Out.push('"');

	for (Count, Character) in Text.chars().enumerate() {
		if Count >= {
			let Eliminated:usize = 32;

			Eliminated
		} {
			Out.push_str("...");

			break;
		}

		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}
