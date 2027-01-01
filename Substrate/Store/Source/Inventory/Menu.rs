//! # LibraryStore::Inventory::Menu: registered menu items
//!
//! ## Contract
//!
//! - `Menu` rows `{ Command, Group, When, Module, Line }` MUST record one menu
//!   item per module append, naming command, group, when-clause and declaration
//!   site.
//! - The key MUST include the declaration line (`Command@Group@Module@Line`):
//!   one module may append the same command and group at two different sites,
//!   and each append is its own row.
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

	Table: Tabular::Storage::Table::Model::Policy::Menu::Const,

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

	Key: |Each: &Type| format!(
		"{}@{}@{}@{}",

		Each.Command,

		Each.Group,

		Each.Module,

		Each.Line.unwrap_or(0)
	),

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
	Store: &std::path::Path,

	Row: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Row, SCHEMA, Scanned, Skipped, Derivation, Projection, Write,
	)
}
