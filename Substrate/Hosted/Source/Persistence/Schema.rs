//! # Hosted::Persistence::Schema: typed persisted-domain schema declaration

/// Shape accepted for a version 0 legacy payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Legacy {
	/// Bare JSON object map: each key is one entry.
	Map,

	/// Bare JSON array stored under `Entry_Key` in the entries map.
	Array {
		/// Entry key that receives the migrated array.
		Entry_Key: &'static str,
	},
}

/// Kind of one declared entry value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field_Kind {
	/// Any JSON value.
	Any,

	/// JSON object.
	Object,

	/// JSON array.
	Array,

	/// JSON string.
	String,

	/// JSON number.
	Number,

	/// JSON boolean.
	Boolean,
}

/// One fixed entry field declared by a schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
	/// Entry key.
	pub Name: &'static str,

	/// Expected value kind.
	pub Kind: Field_Kind,

	/// Whether the key must be present on write.
	pub Required: bool,
}

/// One typed persisted-domain schema.
pub struct Schema {
	/// Domain schema identifier written to the record envelope.
	pub Identifier: &'static str,

	/// Current schema version of the domain.
	pub Version: u32,

	/// Shape accepted for version 0 legacy payloads.
	pub Legacy: Legacy,

	/// Fixed entry fields checked on write; an empty list declares an open
	/// keyed map whose domain validation lives in `Validate`.
	pub Fields: &'static [Field],

	/// Domain validation run on load and write.
	pub Validate: fn(&BBTreeMap<String, Value>) -> Result<(), String>,

	/// Upgrades entries from `From` to `From + 1`; returns whether entries
	/// changed.
	pub Migrate: fn(&mut BBTreeMap<String, Value>, u32) -> Result<bool, String>,
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
