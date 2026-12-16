//! # Store::Keybinding: registered keybinding rules
//!
//! ## What this is
//!
//! `Keybinding` rows: `{ Command, Key, When, Platform, Module, Line }` - one
//! row per keybinding rule a module registers, naming the command, the key
//! chord, the when-clause, the platform and the declaration site.
//!
//! Declared through `Family!` (`Projection: "keybindings"`, `Keys: Summary`).
//!
//! ## What it refuses
//!
//! - A keybinding without a command or a key.

crate::Family! {

	Keybinding,

	Schema: "Land.Knowledge.Keybinding/dev",

	Table: Keybinding,

	Title: "Keybindings",

	Projection: "keybindings",

	Keys: Summary,

	Fields {
		Command: String,

		Key: String,

		When: String,

		Platform: String,

		Module: String,

		Line: Option<u32>,
	},

	Key: |Each: &Type| format!("{}@{}@{}", Each.Command, Each.Key, Each.Module),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Command.is_empty() || Each.Key.is_empty() {
			return Err(String::from("a keybinding needs a command and a key"));
		}

		Ok(())
	},

	Message: "every keybinding names its command, key, when, platform, module and line",
}

/// Replace the keybinding table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&std::path::Path,

	Keybindings:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Keybindings)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write_Txn
			.open_table(crate::Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write_Txn.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Count)
}
