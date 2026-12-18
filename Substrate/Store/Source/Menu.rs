//! # Store::Menu: registered menu items
//!
//! ## Contract
//!
//! - `Menu` rows `{ Command, Group, When, Module, Line }` MUST record one menu
//!   item per module append, naming command, group, when-clause and declaration
//!   site.
//! - Rows MUST be declared through `Family!` (`Projection: "menus"`, `Key_Mode:
//!   Summary`); a menu item without a command MUST be refused.
//!
//! ## Limits
//!
//! - Declaration only; the producer supplies the rows.
//! - No second menu list.

Family! {

	Menu,

	Schema: "Land.Knowledge.Menu/dev",

	Table: Menu,

	Title: "Menus",

	Projection: "menus",

	Key_Mode: Summary,

	Field {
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

	Row:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Row)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes = S!(Try(serde_json::to_vec(&Metadata)))?;

		let mut Meta = S!(Try(Write_Txn.open_table(crate::Table::Metadata)))?;

		S!(Try(Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)))?;
	}

	S!(Try(Write_Txn.commit()))?;

	Ok(Count)
}
