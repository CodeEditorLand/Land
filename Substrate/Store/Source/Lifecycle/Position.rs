//! # LibraryStore::Lifecycle::Position: the derived position of each family (derived -> implemented)
//!
//! ## Contract
//!
//! - `Position` rows `{ Family, Discovered, Modelled, Generated, Implemented,
//!   Gap }` MUST hold one row per family; `Gap` is `Discovered - Implemented`
//!   saturating.
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`); `Derive`
//!   MUST compute them from source tables and `Position_Consistent` MUST gate
//!   the stored table.
//! - A row whose `Gap` is not `Discovered - Implemented` MUST be refused.
//!
//! ## Limits
//!
//! - Derived rows only; source tables are the authority.
//! - No hand-maintained position rows.

Family! {

	Position,

	Schema: "Land.Knowledge.Position/dev",

	Table: Tabular::Storage::Table::Model::State::Position::Const,

	Title: "Position",

	Projection: "positions",

	Key_Mode: Summary,

	Field {
		Family: String,

		Discovered: u64,

		Modelled: u64,

		Generated: u64,

		Implemented: u64,

		Gap: u64,
	},

	Key: |Each: &Type| Each.Family.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty() {
			return Err(String::from("a position needs a family"));
		}

		if Each.Gap != Each.Discovered.saturating_sub(Each.Implemented) {
			return Err(format!(
				"position `{}`: gap {} is not discovered {} - implemented {}",

				Each.Family, Each.Gap, Each.Discovered, Each.Implemented
			));
		}

		Ok(())
	},

	Message: "every position row has a family and its gap equals discovered minus implemented",
}

#[path = "Position/Row.rs"]
pub mod Row;

#[path = "Position/Derive.rs"]
pub mod Derive;

