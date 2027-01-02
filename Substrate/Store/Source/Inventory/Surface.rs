//! # LibraryStore::Inventory::Surface: one inventory surface, its plane and its provider state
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

	Table: Tabular::Storage::Table::Host::Surface::Surface::Const,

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
		Operational::Seal::Require::Fn(
			"a surface",

			&[
				("ID", &Each.ID),

				("Plane", &Each.Plane),

				("Mechanism", &Each.Mechanism),

				("Key", &Each.Key),

				("Source", &Each.Source),
			],
		)?;

		let Expected = ID_Of::Fn(&Each.Plane, &Each.Mechanism, &Each.Key, &Each.Method);

		if Each.ID != Expected {
			return Err(format!(
				"surface id `{}` != canonical `{Expected}`",

				Each.ID
			));
		}

		Operational::Seal::One_Of::Fn(
			"surface",

			&Each.ID,

			"plane",

			&Each.Plane,

			crate::Inventory::Mechanism::Planes::Const,
		)?;

		let Known = crate::Inventory::Mechanism::Defaults()
			.iter()
			.any(|One| One.ID == Each.Mechanism)

			|| crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Host::Surface::Mechanism::Const, &Each.Mechanism);

		S!(Guard(
			Known,

			format!(
				"surface `{}` names unknown mechanism `{}`",

				Each.ID, Each.Mechanism
			)
		));

		Operational::Seal::One_Of::Fn(
			"surface",

			&Each.ID,

			"provider",

			&Each.Provider,

			&[
				crate::Foundation::Vocabulary::Provider::Native::Const,

				crate::Foundation::Vocabulary::Provider::Upstream::Const,

				crate::Foundation::Vocabulary::Provider::Emulated::Const,

				crate::Foundation::Vocabulary::Provider::Remote::Const,

				crate::Foundation::Vocabulary::Provider::Discard::Const,

				crate::Foundation::Vocabulary::Provider::Unknown::Const,
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"surface",

			&Each.ID,

			"status",

			&Each.Status,

			&[
				crate::Foundation::Vocabulary::Status::Derived::Const,

				crate::Foundation::Vocabulary::Status::Declared::Const,

				crate::Foundation::Vocabulary::Status::Observed::Const,

				crate::Foundation::Vocabulary::Status::Hole::Const,
			],
		)?;

		if matches!(
			Each.Status.as_str(),

			crate::Foundation::Vocabulary::Status::Declared::Const
				| crate::Foundation::Vocabulary::Status::Observed::Const
		) && Each.Provider == crate::Foundation::Vocabulary::Provider::Unknown::Const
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

#[path = "Surface/ID_Of.rs"]
pub mod ID_Of;

#[path = "Surface/Census.rs"]
pub mod Census;

/// One census row: a mechanism and its surface counts by status.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Census_Row {
	pub Mechanism: String,

	pub Total: usize,

	pub Derived: usize,

	pub Declared: usize,

	pub Observed: usize,

	pub Hole: usize,
}
