//! # Store::Extension: the built-in extensions the product derives
//!
//! ## What this is
//!
//! `Extension` rows: one record per extension directory the pinned upstream
//! editor declares - its identifier, directory, version, declared entry points
//! and runtime dependencies.
//!
//! ## Why it exists
//!
//! The extension list and its dependency set are knowledge about the pinned
//! source, not a hand-written list in a build script or a package manifest. A
//! derivation reads the manifests once, the store holds the answer, and every
//! consumer (the compile step, the placement of runtime packages, the package
//! manifest gate, the projections) reads the rows instead of re-scanning the
//! tree.
//!
//! Declared through `Family!` (`Projection: "extensions"`, `Key_Mode:
//! Summary`).
//!
//! ## What it refuses
//!
//! - An extension without an identifier or a directory.
//! - A dependency entry without a name.

Family! {

	Extension,

	Schema: "Land.Knowledge.Extension/dev",

	Table: Extension,

	Title: "Extensions",

	Projection: "extensions",

	Key_Mode: Summary,

	Field {
		/// The extension identifier (`publisher.name`).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Directory.is_empty() {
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

					Each.Id, Dependency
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
