//! # LibraryStore::Command: the commands the source registers, in the store
//!
//! ## Contract
//!
//! - `Command` rows MUST record one `registerCommand('id', ...)` call: id,
//!   module, line, file digest and side.
//! - The row key MUST be `ID@Module@Line`: one module may register the same id
//!   at two sites (or hold an earlier object `id:`/const site), and each
//!   registration site is its own row.
//! - A command without a string-literal id MUST be refused; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Derived from source; the coverage check compares the table against source.
//! - No hand-written command list.

use std::path::Path;

use Tabular::Table;

Family! {

	Command,

	Schema: "Land.Knowledge.Command/dev",

	Table: Command,

	Title: "Commands",

	Projection: "commands",

	Key_Mode: Summary,

	Field {
		/// The command id (`registerCommand('workbench.action...')`).
		ID: String,

		Module: String,

		Line: Option<u32>,

		SourceSha256: Option<String>,

		Side: String,

		Derivation: String,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}",

		Each.ID,

		Each.Module,

		Each.Line.unwrap_or(0)
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a command needs an id"));
		}

		Ok(())
	},

	Message: "every command names its id, module, side and derivation",
}

/// Replace the command table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Commands:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {

	crate::Family::Write_With(
		Store, Commands, SCHEMA, Scanned, Skipped, Derivation, Projection,

		Write,
	)
}
