//! # LibraryStore::Inventory::Mechanism: one surface mechanism the inventory enumerates
//!
//! ## Contract
//!
//! - `Mechanism` rows `{ ID, Plane, Collector, Status, Evidence, Derivation }`
//!   MUST record one way a surface can exist; `Status` is `Derived`, `Pending`
//!   or `Excluded`.
//! - A mechanism without id, plane, collector or status, a plane outside
//!   `Planes`, or an unknown status MUST be refused.
//!
//! ## Limits
//!
//! - Mechanisms are the finite universe; instances are `Surface` rows.
//! - A mechanism without a collector is a named hole, not silently complete.

Family! {

	Mechanism,

	Schema: "Land.Knowledge.Mechanism/dev",

	Table: Tabular::Storage::Table::Host::Surface::Mechanism::Const,

	Title: "Mechanisms",

	Projection: "mechanisms",

	Key_Mode: Summary,

	Field {
		/// Stable mechanism id (`getChannel`, `channel-registration`, ...).
		ID: String,

		/// The plane the mechanism belongs to (`RendererMain`, ...).
		Plane: String,

		/// The collector that reads it (`Channels`, `Pending`, ...).
		Collector: String,

		/// `Derived` | `Pending` | `Excluded`.
		Status: String,

		/// Why it is excluded or what the collector reads.
		Evidence: String,

		/// What produced this record.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a mechanism",

			&[
				("ID", &Each.ID),

				("Plane", &Each.Plane),

				("Collector", &Each.Collector),

				("Status", &Each.Status),
			],
		)?;

		Operational::Seal::One_Of::Fn(
			"mechanism",

			&Each.ID,

			"plane",

			&Each.Plane,

			Planes::Const,
		)?;

		Operational::Seal::One_Of::Fn(
			"mechanism",

			&Each.ID,

			"status",

			&Each.Status,

			&[
				crate::Foundation::Vocabulary::Status::Derived::Const,

				crate::Foundation::Vocabulary::Status::Pending::Const,

				crate::Foundation::Vocabulary::Status::Excluded::Const,
			],
		)?;

		Ok(())
	},

	Message: "every mechanism names its id, plane, collector, status and evidence",
}

#[path = "Mechanism/Planes.rs"]
pub mod Planes;

#[path = "Mechanism/Defaults_Decl.rs"]
pub mod Defaults_Decl;
