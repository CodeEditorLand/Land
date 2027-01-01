//! # Hosted::Persistence::Schema_Registry: declared persisted domains
//!
//! ## Contract
//!
//! - `All`: every persisted domain declared once with its schema identifier,
//!   current version, legacy payload shape, fixed entry fields, domain
//!   validation and per-version migration step.
//! - `Find(Identifier)`: returns the declared schema for `Identifier`, or
//!   `None` when the identifier is not declared.
//! - `Resolve(Identifier)`: returns the declared schema for `Identifier`, or
//!   the generic fallback (version `Record::CurrentVersion`, bare-map legacy
//!   payload, open entries, no domain validation) for an undeclared identifier.
//! - `ui-state` declares the persisted workbench storage map owned by
//!   `StorageProvider` (its `$land.schemaVersion` marker is version 2);
//!   `UI_State_Version` is the single version constant its owner reads.
//!
//! ## Limits
//!
//! - `ui-state` validation and marker migration cover the record-level schema;
//!   value compression, sealing, TTL and quota policy remain the
//!   StorageProvider owner's domain policy.
//! - Open keyed-map domains (`memento`, `extension-metadata`, `secret-index`,
//!   `recently-opened`) keep permissive validators so legacy payloads are not
//!   rejected on load; their consumers already tolerate missing or malformed
//!   individual entries.

/// Version of the persisted workbench UI-state map (`ui-state` schema).
pub const UI_State_Version: u32 = 2;

/// Every declared persisted domain schema.
pub const All: &[Schema] = &[
	Schema {
		Identifier: "memento",

		Version: 1,

		Legacy: Legacy::Map,

		Fields: &[],

		Validate: Validate_Any,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "extension-metadata",

		Version: 1,

		Legacy: Legacy::Map,

		Fields: &[],

		Validate: Validate_Any,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "secret-index",

		Version: 1,

		Legacy: Legacy::Map,

		Fields: &[],

		Validate: Validate_Any,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "recently-opened",

		Version: 1,

		Legacy: Legacy::Map,

		Fields: &[
			Field {
				Name: "workspaces",

				Kind: Field_Kind::Array,

				Required: false,
			},
			Field { Name: "files", Kind: Field_Kind::Array, Required: false },
		],

		Validate: Validate_Any,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "sync-userdata",

		Version: 1,

		Legacy: Legacy::Map,

		Fields: &[
			Field { Name: "data", Kind: Field_Kind::Object, Required: true },
			Field {
				Name: "updatedAt",

				Kind: Field_Kind::Number,

				Required: true,
			},
		],

		Validate: Validate_Sync_Userdata,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "dynamic-keybindings",

		Version: 1,

		Legacy: Legacy::Array { Entry_Key: "bindings" },

		Fields: &[Field {
			Name: "bindings",

			Kind: Field_Kind::Array,

			Required: true,
		}],

		Validate: Validate_Dynamic_Keybindings,

		Migrate: Migrate_None,
	},
	Schema {
		Identifier: "ui-state",

		Version: UI_State_Version,

		Legacy: Legacy::Map,

		Fields: &[],

		Validate: Validate_UI_State,

		Migrate: Migrate_UI_State,
	},
];

/// Resolves `Identifier` to its declared schema, or the generic fallback.
pub fn Resolve(Identifier: &str) -> &'static Schema {
	Find(Identifier).unwrap_or(&Fallback)
}

/// Finds `Identifier` in the declared registry.
pub fn Find(Identifier: &str) -> Option<&'static Schema> {
	All.iter().find(|Schema| Schema.Identifier == Identifier)
}

static Fallback: Schema = Schema {
	Identifier: "",

	Version: super::Record::CurrentVersion,

	Legacy: Legacy::Map,

	Fields: &[],

	Validate: Validate_Any,

	Migrate: Migrate_None,
};

fn Validate_Any(_Entries: &BBTreeMap<String, Value>) -> Result<(), String> {
	Ok(())
}

fn Validate_Sync_Userdata(
	Entries: &BBTreeMap<String, Value>,
) -> Result<(), String> {
	match Entries.get("data") {
		Some(Value::Object(_)) => {},

		Some(_) => {
			return Err("entry 'data' must be a JSON object".to_string());
		},

		None => {
			return Err("required entry 'data' is missing".to_string());
		},
	}

	match Entries.get("updatedAt").and_then(Value::as_f64) {
		Some(Stamp) if Stamp.is_finite() && Stamp >= 0.0 => {},

		Some(_) => {
			return Err(
				"entry 'updatedAt' must be a non-negative finite number"
					.to_string(),
			);
		},

		None => {
			return Err(
				"required entry 'updatedAt' is missing or not a number"
					.to_string(),
			);
		},
	}

	Ok(())
}

fn Validate_Dynamic_Keybindings(
	Entries: &BBTreeMap<String, Value>,
) -> Result<(), String> {
	match Entries.get("bindings") {
		Some(Value::Array(_)) => Ok(()),

		Some(_) => Err("entry 'bindings' must be a JSON array".to_string()),

		None => Err("required entry 'bindings' is missing".to_string()),
	}
}

fn Validate_UI_State(Entries: &BBTreeMap<String, Value>) -> Result<(), String> {
	if let Some(Marker) = Entries.get("$land.schemaVersion") {
		if Marker.as_u64() != Some(u64::from(UI_State_Version)) {
			return Err(format!(
				"entry '$land.schemaVersion' must be {UI_State_Version}"
			));
		}
	}

	Ok(())
}

fn Migrate_None(
	_Entries: &mut BBTreeMap<String, Value>,

	_From: u32,
) -> Result<bool, String> {
	Ok(false)
}

fn Migrate_UI_State(
	Entries: &mut BBTreeMap<String, Value>,

	From: u32,
) -> Result<bool, String> {
	if From == 1 {
		Entries.insert(
			"$land.schemaVersion".to_string(),
			serde_json::json!(UI_State_Version),
		);

		return Ok(true);
	}

	Ok(false)
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::Schema::{Field, Field_Kind, Legacy, Schema};
