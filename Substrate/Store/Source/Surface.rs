//! # LibraryStore::Surface: one inventory surface, its plane and its provider state
//!
//! ## Contract
//!
//! - `Surface` rows MUST record one callable/exposed surface keyed
//!   `Plane/Mechanism/Key[/Method]`; `Provider` is `Native`, `Upstream`,
//!   `Emulated`, `Remote`, `Discard` or `Unknown`; `Status` is `Derived`,
//!   `Declared`, `Observed` or `Hole`.
//! - A surface without id, plane, mechanism, key or source, a malformed id, an
//!   unknown plane/mechanism/provider/status, or a non-hole with `Unknown`
//!   provider MUST be refused.
//!
//! ## Limits
//!
//! - Inventory completeness is queries over one table; census counts per
//!   mechanism.
//! - No dropped expression; unresolved ids are named holes.

Family! {

	Surface,

	Schema: "Land.Knowledge.Surface/dev",

	Table: Surface,

	Title: "Surfaces",

	Projection: "surfaces",

	Key_Mode: Summary,

	Field {
		/// Canonical key `Plane/Mechanism/Key[/Method]`.
		ID: String,

		/// The plane (`RendererMain`, `ExtHostMain`, `Tauri`, ...).
		Plane: String,

		/// The `Mechanism` id that produced it (`registerChannel`, ...).
		Mechanism: String,

		/// The channel, command, contribution, proxy or port name.
		Key: String,

		/// The method or event name when the mechanism is method-level.
		Method: String,

		/// The signature or shape name when known.
		Signature: String,

		/// The Element or service that owns the surface.
		Owner: String,

		/// `Native` | `Upstream` | `Emulated` | `Remote` | `Discard` | `Unknown`.
		Provider: String,

		/// The module:line, manifest key or probe sequence (the evidence).
		Source: String,

		/// `Derived` | `Declared` | `Observed` | `Hole`.
		Status: String,

		/// What produced this record.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a surface",

			&[
				("Id", &Each.ID),

				("Plane", &Each.Plane),

				("Mechanism", &Each.Mechanism),

				("Key", &Each.Key),

				("Source", &Each.Source),
			],
		)?;

		let Expected = Id_Of(&Each.Plane, &Each.Mechanism, &Each.Key, &Each.Method);

		if Each.ID != Expected {
			return Err(format!(
				"surface id `{}` != canonical `{Expected}`",

				Each.ID
			));
		}

		Operational::Seal::One_Of(
			"surface",

			&Each.ID,

			"plane",

			&Each.Plane,

			crate::Mechanism::Planes,
		)?;

		let Known = crate::Mechanism::Defaults()
			.iter()
			.any(|One| One.ID == Each.Mechanism)

			|| crate::Seal::Known(Store, Tabular::Table::Mechanism, &Each.Mechanism);

		S!(Guard(
			Known,

			format!(
				"surface `{}` names unknown mechanism `{}`",

				Each.ID, Each.Mechanism
			)
		));

		Operational::Seal::One_Of(
			"surface",

			&Each.ID,

			"provider",

			&Each.Provider,

			&[
				crate::Vocabulary::Provider::Native,

				crate::Vocabulary::Provider::Upstream,

				crate::Vocabulary::Provider::Emulated,

				crate::Vocabulary::Provider::Remote,

				crate::Vocabulary::Provider::Discard,

				crate::Vocabulary::Provider::Unknown,
			],
		)?;

		Operational::Seal::One_Of(
			"surface",

			&Each.ID,

			"status",

			&Each.Status,

			&[
				crate::Vocabulary::Status::Derived,

				crate::Vocabulary::Status::Declared,

				crate::Vocabulary::Status::Observed,

				crate::Vocabulary::Status::Hole,
			],
		)?;

		if matches!(
			Each.Status.as_str(),

			crate::Vocabulary::Status::Declared
				| crate::Vocabulary::Status::Observed
		) && Each.Provider == crate::Vocabulary::Provider::Unknown
		{
			return Err(format!(
				"surface `{}` is {} but names no provider",

				Each.ID, Each.Status
			));
		}

		Ok(())
	},

	Message: "every surface names its id, plane, mechanism, key, provider, source and status",
}

/// The canonical id of one surface: `Plane/Mechanism/Key`, plus `/Method` when
/// the mechanism is method-level.
pub fn Id_Of(Plane:&str, Mechanism:&str, Key:&str, Method:&str) -> String {

	match Method.is_empty() {
		true => format!("{Plane}/{Mechanism}/{Key}"),

		false => format!("{Plane}/{Mechanism}/{Key}/{Method}"),
	}
}

/// One census row: a mechanism and its surface counts by status.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Census_Row {

	pub Mechanism:String,

	pub Total:usize,

	pub Derived:usize,

	pub Declared:usize,

	pub Observed:usize,

	pub Hole:usize,
}

/// Count surfaces per mechanism and status, sorted by mechanism.
pub fn Census(Store:&std::path::Path) -> Result<Vec<Census_Row>, String> {

	let mut By:bbtree::unsync::BBTreeMap<String, Census_Row> =
		bbtree::unsync::BBTreeMap::new();

	for Each in Read(Store)? {
		let Entry = By.entry(Each.Mechanism.clone()).or_insert_with(|| {
			Census_Row {
				Declared:0,

				Derived:0,

				Hole:0,

				Mechanism:Each.Mechanism.clone(),

				Observed:0,

				Total:0,
			}
		});

		Entry.Total += 1;

		match Each.Status.as_str() {
			crate::Vocabulary::Status::Derived => Entry.Derived += 1,

			crate::Vocabulary::Status::Declared => Entry.Declared += 1,

			crate::Vocabulary::Status::Observed => Entry.Observed += 1,

			crate::Vocabulary::Status::Hole => Entry.Hole += 1,

			_ => {},
		}
	}

	Ok(By.into_values().collect())
}
