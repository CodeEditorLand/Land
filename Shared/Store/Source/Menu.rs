//! # Store::Menu: registered menu items
//!
//! ## What this is
//!
//! `Menu` rows: `{ Command, Group, When, Module, Line }` - one row per menu
//! item a module appends, naming the command, the group, the when-clause and
//! the declaration site.
//!
//! Declared through `Family!` (`Projection: "menus"`, `Keys: Summary`).
//!
//! ## What it refuses
//!
//! - A menu item without a command.

use FactoryMacro::T;

Family! {

	Menu,

	Schema: "Land.Knowledge.Menu/dev",

	Table: Menu,

	Title: "Menus",

	Projection: "menus",

	Keys: Summary,

	Fields {
		Command: String,

		Group: String,

		When: String,

		Module: String,

		Line: Option<u32>,
	},

	Key: |Each: &Type| format!("{}@{}@{}", Each.Command, Each.Group, Each.Module),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Command.is_empty() {
			return Err(String::from("a menu item needs a command"));
		}

		Ok(())
	},

	Message: "every menu item names its command, group, when, module and line",
}

/// Replace the menu table with the records one derivation produced and record
/// the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&std::path::Path,

	Rows:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {

	let Count = Write(Store, Rows)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = T!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes = T!(Try(serde_json::to_vec(&Metadata)))?;

		let mut Meta = T!(Try(Write_Txn.open_table(crate::Table::Metadata)))?;

		T!(Try(Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),

			MetadataBytes.as_slice(),
		)))?;
	}

	T!(Try(Write_Txn.commit()))?;

	Ok(Count)
}
