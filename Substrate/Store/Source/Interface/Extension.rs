//! # LibraryStore::Interface::Extension: the built-in extensions the product derives
//!
//! ## Contract
//!
//! - `Extension` rows MUST record one extension directory the pinned upstream
//!   editor declares: identifier, directory, version, entry points and runtime
//!   dependencies.
//! - Rows MUST be declared through `Family!` (`Projection: "extensions"`,
//!   `Key_Mode: Summary`); an extension without identifier or directory, or a
//!   dependency without a name, MUST be refused.
//!
//! ## Limits
//!
//! - Derived from manifests once; consumers read rows instead of rescanning.
//! - No hand-written extension list.

Family! {

	Extension,

	Schema: "Land.Knowledge.Extension/dev",

	Table: Tabular::Storage::Table::Model::Policy::Extension::Const,

	Title: "Extensions",

	Projection: "extensions",

	Key_Mode: Summary,

	Field {
		/// The extension identifier (`publisher.name`).
		ID: String,

		/// The directory under the upstream `extensions/` tree.
		Directory: String,

		Publisher: String,

		Name: String,

		Version: String,

		/// The node entry point (`main`), when declared.
		Main: Option<String>,

		/// The browser entry point (`browser`), when declared.
		Browser: Option<String>,

		/// Declared runtime dependencies, each `name@range`, sorted.
		Dependencies: Vec<String>,

		/// The derivation that produced this row.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Directory.is_empty() {
			return Err(String::from(
				"an extension needs an id and a directory",
			));
		}

		for Dependency in &Each.Dependencies {
			let Valid = match Dependency.rsplit_once('@') {
				Some((Name, Range)) => {
					!Name.is_empty() && !Range.is_empty()
				},

				None => false,
			};

			S!(Guard(
				Valid,

				format!(
					"extension {} has a malformed dependency entry `{}`",

					Each.ID, Dependency
				)
			));
		}

		Ok(())
	},

	Message: "every extension names its id, directory, entry points and dependencies",
}

/// Replace the extension table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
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
