//! # LibraryStore::Knowledge::ContainerRoute: one persisted NoticeChannelRoute projection
//!
//! ## Contract
//!
//! - `ContainerRoute` rows `{ ID, Route, Provenance }` MUST record the typed
//!   `Carrier::NoticeChannelRoute` projection of one ContainerChannel.
//! - `ID` and `Provenance` MUST be non-empty.
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_routes"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - Carrier owns `NoticeChannelRoute`; the owning Channel is
//!   `ContainerChannel` and this row never duplicates it.

Family! {

	ContainerRoute,

	Schema: "Land.Knowledge.ContainerRoute/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerRoute::Const,

	Title: "ContainerRoutes",

	Projection: "container_routes",

	Field {
		/// Stable route identity.
		ID: String,

		/// Canonical typed route projection.
		Route: Carrier::NoticeChannelRoute,

		/// Producing verb or binary.
		Provenance: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Provenance.is_empty() {
			return Err(String::from(
				"a container route needs an id and a provenance",
			));
		}

		Ok(())
	},

	Message: "every container route names its id, typed route projection and provenance",
}
