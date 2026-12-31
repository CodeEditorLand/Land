//! # LibraryStore::Knowledge::ContainerDelivery: one persisted NoticeChannelDelivery projection
//!
//! ## Contract
//!
//! - `ContainerDelivery` rows `{ ID, Delivery, Provenance }` MUST record the
//!   typed `Carrier::NoticeChannelDelivery` projection of one ContainerChannel.
//! - `ID` and `Provenance` MUST be non-empty.
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_deliveries"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - Carrier owns `NoticeChannelDelivery`; the owning Channel is
//!   `ContainerChannel` and this row never duplicates it.

Family! {

	ContainerDelivery,

	Schema: "Land.Knowledge.ContainerDelivery/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerDelivery::Const,

	Title: "ContainerDeliveries",

	Projection: "container_deliveries",

	Field {
		/// Stable delivery identity.
		ID: String,

		/// Canonical typed delivery projection.
		Delivery: Carrier::NoticeChannelDelivery,

		/// Producing verb or binary.
		Provenance: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Provenance.is_empty() {
			return Err(String::from(
				"a container delivery needs an id and a provenance",
			));
		}

		Ok(())
	},

	Message: "every container delivery names its id, typed delivery projection and provenance",
}
