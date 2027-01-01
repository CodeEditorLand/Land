//! # Hosted::Persistence::Record: typed versioned record envelope

/// Envelope format marker written by this owner.
pub const Format: &str = "land.persistence/1";

/// Fallback record schema version for undeclared schema identifiers.
pub const CurrentVersion: u32 = 1;

/// One typed persisted record.
///
/// On disk the envelope is:
/// `{ "format": "land.persistence/1", "schema": "<domain>", "version": <n>,
/// "updated": <unix millis>, "entries": { "<key>": <json value> } }`.
///
/// The declared domain schema (`Schema_Registry::Resolve`) owns the current
/// version and migration steps; `CurrentVersion` is used only for undeclared
/// identifiers. A legacy payload is version 0: either a bare JSON object map
/// or the schema-declared array shape; `Decode` migrates it through
/// `Migration::Apply`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Record {
	/// Envelope format marker (`Format`).
	#[serde(rename = "format")]
	pub Format: String,

	/// Domain schema identifier bound to the store.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// Record schema version (the declared domain version after migration).
	#[serde(rename = "version")]
	pub Version: u32,

	/// Unix epoch milliseconds of the last successful write, or 0 when loaded
	/// from a legacy record that carried no timestamp.
	#[serde(rename = "updated")]
	pub Updated: u64,

	/// Deterministically ordered entry map.
	#[serde(rename = "entries")]
	pub Entries: BBTreeMap<String, Value>,
}

/// Result of decoding one persisted payload.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
	/// Migrated current-version record.
	pub Record: Record,

	/// Whether a legacy payload or older version was migrated during decode.
	pub Migrated: bool,
}

impl Record {
	/// Creates an empty current-version record for `Schema`.
	pub fn Empty(Schema: &str) -> Record {
		Record {
			Format: Format.to_string(),

			Schema: Schema.to_string(),

			Version: Schema_Registry::Resolve(Schema).Version,

			Updated: 0,

			Entries: BBTreeMap::new(),
		}
	}

	/// Creates a current-version record with `Entries` and `Updated`.
	pub fn New(
		Schema: &str,

		Entries: BBTreeMap<String, Value>,

		Updated: u64,
	) -> Record {
		Record {
			Format: Format.to_string(),

			Schema: Schema.to_string(),

			Version: Schema_Registry::Resolve(Schema).Version,

			Updated,

			Entries,
		}
	}

	/// Encodes the record as pretty JSON text.
	pub fn Encode(&self) -> Result<String, String> {
		serde_json::to_string_pretty(self)
			.map_err(|Cause| format!("encode persisted record: {Cause}"))
	}

	/// Decodes `Text` from `Path` as `Schema`.
	///
	/// Accepts the typed envelope and the schema-declared legacy payload shape
	/// (version 0). Refuses a payload that does not match the declared legacy
	/// shape, an unknown envelope format, a schema mismatch, a version newer
	/// than the declared schema version and entries that violate the declared
	/// domain validation.
	pub fn Decode(
		Path: &Path,

		Text: &str,

		Schema: &str,
	) -> Result<Decoded, Error> {
		let Parsed: Value = serde_json::from_str(Text).map_err(|Cause| {
			Error::Serialization {
				Description: format!(
					"parse persisted record '{}': {Cause}",
					Path.display()
				),

				Path: Path.to_path_buf(),
			}
		})?;

		let Domain = Schema_Registry::Resolve(Schema);

		let Envelope = Parsed
			.as_object()
			.and_then(|Object| Object.get("format"))
			.and_then(Value::as_str)
			.is_some_and(|Marker| Marker.starts_with("land.persistence/"));

		if Envelope {
			let Value::Object(Object) = Parsed else {
				unreachable!("envelope detection requires a JSON object")
			};

			let mut Record: Record = serde_json::from_value(Value::Object(
				Object,
			))
			.map_err(|Cause| {
				Error::Serialization {
					Description: format!(
						"decode persisted record '{}': {Cause}",
						Path.display()
					),

					Path: Path.to_path_buf(),
				}
			})?;

			if Record.Format != Format {
				return Err(Error::UnsupportedFormat {
					Path: Path.to_path_buf(),

					Format: Record.Format,
				});
			}

			if Record.Schema != Schema {
				return Err(Error::SchemaMismatch {
					Path: Path.to_path_buf(),

					Expected: Schema.to_string(),

					Actual: Record.Schema,
				});
			}

			if Record.Version > Domain.Version {
				return Err(Error::UnsupportedVersion {
					Path: Path.to_path_buf(),

					Version: Record.Version,
				});
			}

			let Migrated = Migration::Apply(&mut Record, Schema)?;

			Codec::Validate(Domain, &Record.Entries).map_err(
				|Description| {
					Error::Validation {
						Path: Path.to_path_buf(),

						Schema: Schema.to_string(),

						Description,
					}
				},
			)?;

			Ok(Decoded { Record, Migrated })
		} else {
			let mut Record = match Domain.Legacy {
				Legacy::Map => {
					let Value::Object(Object) = Parsed else {
						return Err(Error::Serialization {
							Description: format!(
								"persisted record '{}' must be a JSON object",
								Path.display()
							),

							Path: Path.to_path_buf(),
						});
					};

					Record {
						Format: Format.to_string(),

						Schema: Schema.to_string(),

						Version: 0,

						Updated: 0,

						Entries: Object.into_iter().collect(),
					}
				},

				Legacy::Array { Entry_Key } => {
					let Value::Array(Items) = Parsed else {
						return Err(Error::Serialization {
							Description: format!(
								"legacy persisted record '{}' must be a JSON \
								 array",
								Path.display()
							),

							Path: Path.to_path_buf(),
						});
					};

					let mut Entries = BBTreeMap::new();

					Entries.insert(Entry_Key.to_string(), Value::Array(Items));

					Record {
						Format: Format.to_string(),

						Schema: Schema.to_string(),

						Version: 0,

						Updated: 0,

						Entries,
					}
				},
			};

			let _ = Migration::Apply(&mut Record, Schema)?;

			Codec::Validate(Domain, &Record.Entries).map_err(
				|Description| {
					Error::Validation {
						Path: Path.to_path_buf(),

						Schema: Schema.to_string(),

						Description,
					}
				},
			)?;

			Ok(Decoded { Record, Migrated: true })
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::{Codec, Error::Error, Migration, Schema::Legacy, Schema_Registry};
