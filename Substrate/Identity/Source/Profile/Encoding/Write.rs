//! # Identity::Profile::Encoding::Write: write one value in canonical order
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Value>) -> Error::Result::ErrorResultType<()>`: writes one
//!   value, in canonical order, into the output.
//!
//! ## Limits
//!
//! - Refuses non-integer numbers, non-portable integers and non-ASCII keys.

/// Write one value, in canonical order, into the output.
pub(super) fn Fn(
	Out: &mut String,

	Value: &Value,
) -> Error::Result::ErrorResultType<()> {
	match Value {
		Value::Null => Out.push_str("null"),

		Value::Bool(Each) => {
			match Each {
				true => Out.push_str("true"),

				false => Out.push_str("false"),
			};
		},

		Value::Number(Each) => {
			let Integer = Each.as_i64().ok_or_else(|| {
				Error::IdentityErrorEnum::Refused(format!(
					"{Each} is not an integer the contract can spell"
				))
			})?;

			match Integer.unsigned_abs() > super::Portable::Const as u64 {
				true => {
					return Err(Error::IdentityErrorEnum::Refused(format!(
						"{Integer} is outside the portable integer range"
					)));
				},

				false => {},
			}

			Out.push_str(&Integer.to_string());
		},

		Value::String(Each) => super::Escape::Fn(Out, Each),

		Value::Array(Each) => {
			Out.push('[');

			for (Index, Item) in Each.iter().enumerate() {
				match Index {
					0 => {},

					_ => Out.push(','),
				}

				super::Write::Fn(Out, Item)?;
			}

			Out.push(']');
		},

		Value::Object(Each) => {
			let mut Keys: Vec<&String> = Each.keys().collect();

			Keys.sort();

			Out.push('{');

			for (Index, Key) in Keys.into_iter().enumerate() {
				match Key.is_ascii() {
					true => {},

					false => {
						return Err(Error::IdentityErrorEnum::Refused(
							format!("{Key:?} is not an ASCII object key"),
						));
					},
				}

				match Index {
					0 => {},

					_ => Out.push(','),
				}

				super::Escape::Fn(Out, Key);

				Out.push(':');

				match Each.get(Key) {
					Some(Value) => {
						super::Write::Fn(Out, Value)?;
					},

					None => {},
				}
			}

			Out.push('}');
		},
	}

	Ok(())
}

use serde_json::Value;

use super::super::super::Error;
