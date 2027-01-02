//! # Reactor::Codec::Shape::Describe: stable text rendering of a shape
//!
//! ## Contract
//!
//! - The rendering is deterministic and round-trips through `Shape::Parse` for
//!   shapes produced by the parser: parsing the description yields an equal
//!   shape.
//! - Union/intersection members that would re-associate differently are
//!   parenthesized, and object field names that are not identifiers are quoted.
//!
//! ## Limits
//!
//! - The text is a description, not necessarily valid TypeScript for manually
//!   assembled shapes (for example a nested union).

use super::{Parse::Is_Identifier::Fn as Is_Identifier, Shape};

/// Render the stable text form of `This`.
pub fn Describe(This: &Shape) -> String {
	match This {
		Shape::Any => "any".to_string(),

		Shape::Unknown => "unknown".to_string(),

		Shape::Never => "never".to_string(),

		Shape::Null => "null".to_string(),

		Shape::Undefined => "undefined".to_string(),

		Shape::Void => "void".to_string(),

		Shape::Boolean => "boolean".to_string(),

		Shape::Number => "number".to_string(),

		Shape::String => "string".to_string(),

		Shape::LiteralString(Value) => Quote_String(Value),

		Shape::LiteralNumber(Value) => Value.clone(),

		Shape::LiteralBoolean(Value) => Value.to_string(),

		Shape::Array(Inner) => {
			match Inner.as_ref() {
				Shape::Union(_)
				| Shape::Intersection(_)
				| Shape::Function(..) => {
					format!("({})[]", Describe(Inner))
				},

				_ => format!("{}[]", Describe(Inner)),
			}
		},

		Shape::Tuple(Elements) => {
			let Rendered: Vec<String> = Elements.iter().map(Describe).collect();

			format!("[{}]", Rendered.join(", "))
		},

		Shape::Union(Members) => {
			{
				let Eliminated: Vec<String> = Members
					.iter()
					.map(|Member| Describe_Member(Member))
					.collect();

				Eliminated
			}
			.join(" | ")
		},

		Shape::Intersection(Members) => {
			{
				let Eliminated: Vec<String> = Members
					.iter()
					.map(|Member| Describe_Member(Member))
					.collect();

				Eliminated
			}
			.join(" & ")
		},

		Shape::Object(Fields) => {
			let Parts: Vec<String> = Fields
				.iter()
				.map(|(Name, Field_Shape, Optional)| {
					let Rendered_Name = if Is_Identifier(Name) {
						Name.clone()
					} else {
						Quote_String(Name)
					};

					if *Optional {
						format!("{Rendered_Name}?: {}", Describe(Field_Shape))
					} else {
						format!("{Rendered_Name}: {}", Describe(Field_Shape))
					}
				})
				.collect();

			if Parts.is_empty() {
				"{}".to_string()
			} else {
				format!("{{ {} }}", Parts.join("; "))
			}
		},

		Shape::Record(Value_Shape) => {
			format!("{{ [key: string]: {} }}", Describe(Value_Shape))
		},

		Shape::Function(Params, Returns) => {
			let Rendered: Vec<String> = Params
				.iter()
				.enumerate()
				.map(|(Index, Param)| {
					format!("arg{Index}: {}", Describe(Param))
				})
				.collect();

			format!("({}) => {}", Rendered.join(", "), Describe(Returns))
		},

		Shape::Thenable(Inner) => format!("Thenable<{}>", Describe(Inner)),

		Shape::Promise(Inner) => format!("Promise<{}>", Describe(Inner)),

		Shape::Disposable => "Disposable".to_string(),

		Shape::UnknownNamed(Name) => Name.clone(),
	}
}

/// Render one union/intersection member, parenthesizing shapes whose own
/// top-level operator would otherwise bind differently.
fn Describe_Member(Member: &Shape) -> String {
	match Member {
		Shape::Union(_) | Shape::Intersection(_) | Shape::Function(..) => {
			format!("({})", Describe(Member))
		},

		_ => Describe(Member),
	}
}

/// Quote a string literal deterministically.
fn Quote_String(Value: &str) -> String {
	let mut Out = String::with_capacity(Value.len() + 2);

	Out.push('"');

	for Character in Value.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			'\0' => Out.push_str("\\0"),

			Other if Other.is_control() => {
				Out.push_str(&format!("\\u{{{:X}}}", Other as u32));
			},

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}
