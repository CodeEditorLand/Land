//! # Store::Surface: one inventory surface, its plane and its provider state
//!
//! ## What this is
//!
//! `Surface` rows: one record per callable or exposed surface the product can
//! see - an IPC channel, a channel method, a Tauri command, a manifest
//! contribution, a service, a host port. `Id` is the canonical key
//! `Plane/Mechanism/Key[/Method]`; `Mechanism` names a `Mechanism` row;
//! `Provider` is the section 7 provider state (`Native`, `Upstream`,
//! `Emulated`, `Remote`, `Discard`, `Unknown`); `Status` says whether the row
//! came from a scan (`Derived`), an authored declaration (`Declared`), a
//! runtime probe (`Observed`) or an unresolved expression (`Hole`).
//!
//! ## Why it exists
//!
//! The inventory is only complete when every mechanism's instances are rows
//! with a source and a provider state, and every unresolved id is a named
//! hole rather than a dropped expression. As rows, `Every_Surface_Has_A_Row`,
//! `Every_GetChannel_Has_A_Provider` and `Inventory_Closure_Current` are
//! queries over one table; the census counts instances per mechanism.
//!
//! ## What it refuses
//!
//! - A surface without an id, plane, mechanism, key or source.
//! - An id that is not `Plane/Mechanism/Key[/Method]`.
//! - A plane outside `Mechanism::Planes`, or a mechanism outside the declared
//!   defaults and the store.
//! - A provider outside `Native`, `Upstream`, `Emulated`, `Remote`, `Discard`,
//!   `Unknown`; a non-hole surface with provider `Unknown`.
//! - A status outside `Derived`, `Declared`, `Observed`, `Hole`.

Family! {

	Surface,

	Schema: "Land.Knowledge.Surface/dev",

	Table: Surface,

	Title: "Surfaces",

	Projection: "surfaces",

	Keys: Summary,

	Fields {
		/// Canonical key `Plane/Mechanism/Key[/Method]`.
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		crate::Seal::Require(
			"a surface",

			&[
				("Id", &Each.Id),

				("Plane", &Each.Plane),

				("Mechanism", &Each.Mechanism),

				("Key", &Each.Key),

				("Source", &Each.Source),
			],
		)?;

		let Expected = Id_Of(&Each.Plane, &Each.Mechanism, &Each.Key, &Each.Method);

		if Each.Id != Expected {
			return Err(format!(
				"surface id `{}` != canonical `{Expected}`",

				Each.Id
			));
		}

		crate::Seal::One_Of(
			"surface",

			&Each.Id,

			"plane",

			&Each.Plane,

			crate::Mechanism::Planes,
		)?;

		let Known = crate::Mechanism::Defaults()
			.iter()
			.any(|One| One.Id == Each.Mechanism)

			|| crate::Seal::Known(Store, crate::Table::Mechanism, &Each.Mechanism);

		if !Known {
			return Err(format!(
				"surface `{}` names unknown mechanism `{}`",

				Each.Id, Each.Mechanism
			));
		}

		crate::Seal::One_Of(
			"surface",

			&Each.Id,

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

		crate::Seal::One_Of(
			"surface",

			&Each.Id,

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

				Each.Id, Each.Status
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
	let mut By:std::collections::BTreeMap<String, Census_Row> =
		std::collections::BTreeMap::new();

	for Each in Read(Store)? {
		let Entry = By.entry(Each.Mechanism.clone()).or_insert_with(|| {
			Census_Row {
				Mechanism:Each.Mechanism.clone(),

				Total:0,

				Derived:0,

				Declared:0,

				Observed:0,

				Hole:0,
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
