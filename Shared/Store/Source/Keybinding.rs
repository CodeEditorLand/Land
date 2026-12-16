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
