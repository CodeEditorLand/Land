//! # Store::Keybinding: registered keybinding rules
//!
//! ## Contract
//!
//! - `Keybinding` rows `{ Command, Key, When, Platform, Module, Line }` MUST
//!   record one keybinding rule with command, chord, when-clause, platform and
//!   declaration site.
//! - Rows MUST be declared through `Family!` (`Projection: "keybindings"`,
//!   `Key_Mode: Summary`); a keybinding without command or key MUST be refused.
//!
//! ## Limits
//!
//! - Declaration only; no second keybinding list.
//! - Producer supplies the rows.

Family! {

	Keybinding,

	Schema: "Land.Knowledge.Keybinding/dev",

	Table: Keybinding,

	Title: "Keybindings",

	Projection: "keybindings",

	Key_Mode: Summary,

	Field {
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

	let Metadata = serde_json::json!({
		"Derivation":Derivation,
		"Projection":Projection,
		"Scanned":Scanned,
		"Schema":SCHEMA,
		"Scope":"global",
		"Skipped":Skipped,
	});

	crate::Family::Write_Metadata(
		Store,

		&Tabular::Table::Metadata_For(Projection),

		&Metadata,
	)?;

	Ok(Count)
}
