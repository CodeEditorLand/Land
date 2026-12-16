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

crate::Family! {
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
