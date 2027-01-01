//! # Hosted::Persistence::Codec: schema-derived entry codecs
//!
//! ## Contract
//!
//! - Codecs are derived from the declared `Schema` table: `Fields` describes
//!   the fixed entry shape checked on write, `Validate` is the domain invariant
//!   checked on load and write, and `Encode`/`Decode` are the one JSON codec
//!   pair for entries. No domain hand-writes its own serializer.
//! - `Validate(Schema, Entries)` runs the domain validator only (tolerant load
//!   path); `Validate_Write` checks the fixed fields first and then the domain
//!   validator (write path); `Encode` validates and pretty-prints entries;
//!   `Decode` parses a JSON object of entries and validates it.
//!
//! ## Limits
//!
//! - Field checks are JSON kind checks, not value-level schema validation; the
//!   domain `Validate` function owns value invariants.
//! - `Encode`/`Decode` cover the entries map only; the record envelope codec
//!   lives in `Record`.

/// Validates entries against the domain validator declared by `Schema`.
pub fn Validate(
	Schema: &Schema,

	Entries: &BBTreeMap<String, Value>,
) -> Result<(), String> {
	(Schema.Validate)(Entries)
}

/// Validates entries for writing: fixed fields first, then domain validation.
pub fn Validate_Write(
	Schema: &Schema,

	Entries: &BBTreeMap<String, Value>,
) -> Result<(), String> {
	for Field in Schema.Fields {
		match Entries.get(Field.Name) {
			Some(Value) => Check_Field(Field, Value)?,

			None if Field.Required => {
				return Err(format!(
					"required entry '{}' is missing",
					Field.Name
				));
			},

			None => {},
		}
	}

	Validate(Schema, Entries)
}

/// Encodes entries as pretty JSON after write validation.
pub fn Encode(
	Schema: &Schema,

	Entries: &BBTreeMap<String, Value>,
) -> Result<String, String> {
	Validate_Write(Schema, Entries)?;

	serde_json::to_string_pretty(Entries)
		.map_err(|Cause| format!("encode persisted entries: {Cause}"))
}

/// Decodes a JSON object of entries and validates them against `Schema`.
pub fn Decode(
	Schema: &Schema,

	Text: &str,
) -> Result<BBTreeMap<String, Value>, String> {
	let Parsed: Value = serde_json::from_str(Text)
		.map_err(|Cause| format!("parse persisted entries: {Cause}"))?;

	let Value::Object(Object) = Parsed else {
		return Err("persisted entries must be a JSON object".to_string());
	};

	let Entries: BBTreeMap<String, Value> = Object.into_iter().collect();

	Validate(Schema, &Entries)?;

	Ok(Entries)
}

fn Check_Field(Field: &Field, Value: &Value) -> Result<(), String> {
	let Matches = match Field.Kind {
		Field_Kind::Any => true,

		Field_Kind::Object => Value.is_object(),

		Field_Kind::Array => Value.is_array(),

		Field_Kind::String => Value.is_string(),

		Field_Kind::Number => Value.is_number(),

		Field_Kind::Boolean => Value.is_boolean(),
	};

	if Matches {
		Ok(())
	} else {
		Err(format!("entry '{}' has the wrong JSON kind", Field.Name))
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::Schema::{Field, Field_Kind, Schema};
