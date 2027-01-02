//! # LibraryStore::Upstream::PromptLocation: upstream prompt/agent directory rows
//!
//! ## Contract
//!
//! - `PromptLocation` rows MUST record one directory reflected from VS Code's
//!   prompt-file location declarations: `Family`, `Name`, `Path`, `Source`,
//!   `Storage` and `Origin` (`<file>#<Family>.<Name>`, the declaring file
//!   plus declaration family and name).
//! - The row key MUST be `Name`.
//! - A row without a name, path or origin MUST be refused.

Family! {

	PromptLocation,

	Schema: "Land.Knowledge.PromptLocation/dev",

	Table: Tabular::Storage::Table::Upstream::PromptLocation::Const,

	Title: "PromptLocations",

	Projection: "promptLocations",

	Key_Mode: Summary,

	Field {
		/// The declaration family (`Folder` or a `DEFAULT_*` array name).
		Family: String,

		/// The unique row name (`<Family>` or `<Family>[<index>]`).
		Name: String,

		/// The resolved directory path (may start with `~/`).
		Path: String,

		/// The policy source selector, empty when absent.
		Source: String,

		/// The policy storage selector, empty when absent.
		Storage: String,

		/// The upstream origin: `<file>#<Family>.<Name>`.
		Origin: String,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty()

			|| Each.Path.is_empty()

			|| Each.Origin.is_empty()

		{
			return Err(String::from(
				"a prompt location needs a name, path and origin",
			));
		}

		Ok(())
	},

	Message: "every prompt location names its path, family and origin",
}

use std::path::Path;

use Tabular::Storage::Table;
