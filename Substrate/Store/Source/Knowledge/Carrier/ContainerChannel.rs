//! # LibraryStore::Knowledge::ContainerChannel: one persisted core Channel row
//!
//! ## Contract
//!
//! - `ContainerChannel` rows `{ ID, Channel, Provenance }` MUST record one core
//!   `Carrier::Channel` row: the typed route/transport/delivery model with its
//!   closed `ChannelKind`.
//! - `ID` and `Provenance` MUST be non-empty; a set `Channel.ChannelID` MUST
//!   equal `ID` (one identity).
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_channels"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - Carrier owns `Channel`; route and delivery projections are
//!   `ContainerRoute` and `ContainerDelivery`, never duplicate Channel rows.

Family! {

	ContainerChannel,

	Schema: "Land.Knowledge.ContainerChannel/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerChannel::Const,

	Title: "ContainerChannels",

	Projection: "container_channels",

	Field {
		/// Stable channel identity.
		ID: String,

		/// Canonical typed Channel row (route + delivery model).
		Channel: Carrier::Channel,

		/// Producing verb or binary.
		Provenance: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Provenance.is_empty() {
			return Err(String::from(
				"a container channel needs an id and a provenance",
			));
		}

		if !Each.Channel.ChannelID.is_empty() && Each.Channel.ChannelID != Each.ID {
			return Err(format!(
				"container channel `{}` names channel id `{}`",

				Each.ID, Each.Channel.ChannelID
			));
		}

		Ok(())
	},

	Message: "every container channel names its id, typed Channel row and provenance",
}
