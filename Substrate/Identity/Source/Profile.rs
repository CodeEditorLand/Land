//! # Identity::Profile: how one value becomes canonical bytes
//!
//! ## Contract
//!
//! - `Enum` names the two published profiles: `Declared` (declaration order,
//!   `0x0A` separator) and `Sorted` (sorted keys, `0x00` separator).
//! - `Name(&self) -> &'static str`: returns the profile name used in a schema-2
//!   domain namespace.
//! - `Separator(&self) -> u8`: returns the one byte between the domain and the
//!   canonical value.
//! - `Canonical(&self, <Value>) -> Error::Result::Type<String>`: encodes a JSON
//!   tree under the profile; `Declared` serialises it as it stands and `Sorted`
//!   uses `Encoding::Fn`.
//! - `Contract(&self, <Domain>, <Value>) -> Error::Result::Type<Digest::Type>`:
//!   seals a recorded foreign domain and a JSON tree.
//! - `MUST` keep each profile's separator part of its contract rather than a
//!   formatting choice.
//! - `MUST` support only `Declared` and `Sorted`; a third profile would need
//!   its own vectors before it could be named (mechanism: closed `Enum`).
//!
//! ## Limits
//!
//! - `Declared` does not sort object keys or validate portable integers; it
//!   serialises the tree as it stands.
//! - A profile is only the encoding contract; domain names live in `Domain`.
//!
//! Implementation detail: `Name` and `Separator` are read by `Domain::Name`
//! and `Seal` alone.
//!
//! Cohesive mechanism: `Enum` and `Encoding::Fn` publish one profile contract
//! and cannot diverge.

pub mod Encoding {
	//! # Identity::Profile::Encoding: the sorted canonical bytes of a JSON tree
	//!
	//! ## Contract
	//!
	//! - `Fn(Value:&Value) -> Error::Result::Type<String>`: writes compact JSON
	//!   with object keys sorted, no inter-token whitespace, non-ASCII string
	//!   characters as UTF-8, and only null, booleans, portable integers,
	//!   strings, arrays and objects with ASCII keys.
	//! - `MUST` sort object keys and write non-ASCII string characters as UTF-8
	//!   rather than `\u` escapes.
	//! - Refuses a non-integer number or an integer outside `+/-(2^53 - 1)`
	//!   when writing it (mechanism: `Error::Result::Type`).
	//! - Refuses a non-ASCII object key when writing an object (mechanism:
	//!   `Error::Result::Type`).
	//!
	//! ## Limits
	//!
	//! - Does not refuse duplicate object keys; `serde_json` collapses them
	//!   before the tree reaches this encoder.
	//! - Has one compact form; there is no pretty or indented output.
	//! - Escapes quotes, backslashes and control characters, but not non-ASCII
	//!   characters.
	//!
	//! Implementation detail: `Portable`, `Write` and `Escape` are used by `Fn`
	//! alone.

	use serde_json::Value;

	use super::super::Error;

	/// The largest integer the contract calls portable.
	const Portable:i64 = 9007199254740991;

	/// The canonical bytes of one JSON tree.
	///
	/// # Errors
	///
	/// Returns `Error::Enum::Refused` for a non-integer number, an integer
	/// outside the portable range, or a non-ASCII object key.
	pub fn Fn(Value:&Value) -> Error::Result::Type<String> {
		let mut Out = String::new();

		Write(&mut Out, Value)?;

		Ok(Out)
	}

	/// Write one value, in canonical order, into the output.
	fn Write(Out:&mut String, Value:&Value) -> Error::Result::Type<()> {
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
					Error::Enum::Refused(format!(
						"{Each} is not an integer the contract can spell"
					))
				})?;

				match Integer.unsigned_abs() > Portable as u64 {
					true => {
						return Err(Error::Enum::Refused(format!(
							"{Integer} is outside the portable integer range"
						)));
					},

					false => {},
				}

				Out.push_str(&Integer.to_string());
			},

			Value::String(Each) => Escape(Out, Each),

			Value::Array(Each) => {
				Out.push('[');

				for (Index, Item) in Each.iter().enumerate() {
					match Index {
						0 => {},

						_ => Out.push(','),
					}

					Write(Out, Item)?;
				}

				Out.push(']');
			},

			Value::Object(Each) => {
				let mut Keys:Vec<&String> = Each.keys().collect();

				Keys.sort();

				Out.push('{');

				for (Index, Key) in Keys.into_iter().enumerate() {
					match Key.is_ascii() {
						true => {},

						false => {
							return Err(Error::Enum::Refused(format!(
								"{Key:?} is not an ASCII object key"
							)));
						},
					}

					match Index {
						0 => {},

						_ => Out.push(','),
					}

					Escape(Out, Key);

					Out.push(':');

					match Each.get(Key) {
						Some(Value) => {
							Write(Out, Value)?;
						},

						None => {},
					}
				}

				Out.push('}');
			},
		}

		Ok(())
	}

	/// One string, escaped the way the sorted contract escapes one.
	fn Escape(Out:&mut String, Value:&str) {
		Out.push('"');

		for Each in Value.chars() {
			match Each {
				'"' => Out.push_str("\\\""),

				'\\' => Out.push_str("\\\\"),

				'\u{08}' => Out.push_str("\\b"),

				'\u{0C}' => Out.push_str("\\f"),

				'\n' => Out.push_str("\\n"),

				'\r' => Out.push_str("\\r"),

				'\t' => Out.push_str("\\t"),

				Each if (Each as u32) < 0x20 => {
					Out.push_str(&format!("\\u{:04x}", Each as u32));
				},

				Each => Out.push(Each),
			}
		}

		Out.push('"');
	}
}

use super::{Digest, Error, Seal};

/// One published canonicalisation contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// Declaration order, compact JSON, the `0x0A` separator - the v1 contract.
	Declared,

	/// Sorted object keys, compact JSON, the `0x00` separator.
	Sorted,
}

impl Enum {

	/// The profile's name, as a schema-2 domain namespace spells it.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::Declared => "Declared",

			Enum::Sorted => "Sorted",
		}
	}

	/// The one byte between the domain and the canonical value.
	pub fn Separator(&self) -> u8 {
		match self {
			Enum::Declared => 0x0A,

			Enum::Sorted => 0x00,
		}
	}

	/// The profile's canonical bytes of a JSON tree.
	///
	/// The Declared arm serialises the tree as it stands: declaration order is
	/// a property of a typed record, and a tree has none. The Sorted arm is the
	/// published sorted contract and validates the tree it is given.
	///
	/// # Errors
	///
	/// Returns `Error::Enum::Refused` when the `Sorted` encoding refuses the
	/// tree or when `serde_json` cannot serialise the `Declared` form.
	pub fn Canonical(
		&self,

		Value:&serde_json::Value,
	) -> Error::Result::Type<String> {
		match self {
			Enum::Declared => {
				serde_json::to_string(Value).map_err(|Each| {
					Error::Enum::Refused(format!(
						"Identity::Profile: a JSON tree serialises: {Each}"
					))
				})
			},

			Enum::Sorted => self::Encoding::Fn(Value),
		}
	}

	/// The digest of a recorded foreign domain and a JSON tree.
	///
	/// This is the entry point the recorded sorted vectors are replayed
	/// through: their contract is defined over JSON, so the value is a tree
	/// rather than one of this context's sealed types. It is deliberately not
	/// the path `Fingerprint` and `Seal` take, so an arbitrary `Serialize`
	/// still cannot reach a build key.
	///
	/// # Errors
	///
	/// Returns the error from `Canonical` when the tree cannot be encoded.
	pub fn Contract(
		&self,

		Domain:&str,

		Value:&serde_json::Value,
	) -> Error::Result::Type<Digest::Type> {
		let Canonical = self.Canonical(Value)?;

		Ok(Seal::Bytes(*self, Domain.as_bytes(), &Canonical))
	}
}
