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
