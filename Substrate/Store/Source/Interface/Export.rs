//! # LibraryStore::Interface::Export: one Element-agnostic export record
//!
//! ## Contract
//!
//! - `Export` rows `{ ID, Owner, Dialect, Operation, Schema, Version, Inputs,
//!   Outputs, Requires, Provides, Source, Digest }` MUST be a valid
//!   `Composite::Vocabulary::Export::Export::Struct` and carry the digest of
//!   their own text form.
//! - A row without an owner, dialect, operation, schema, version, source or
//!   digest, an id outside its owner namespace, a dialect without a dot, or a
//!   duplicate list entry MUST be refused.
//!
//! ## Limits
//!
//! - Stores declarations only; dialect conformance, resolution and projection
//!   belong to Exchange.
//! - The row is self-sealing; a changed row needs a changed digest.

Family! {

	Export,

	Schema: "Land.Knowledge.Export/dev",

	Table: Tabular::Storage::Table::Host::Surface::Export::Const,

	Title: "Exports",

	Projection: "exports",

	Field {
		/// Stable identity `Owner/Name`.
		ID: String,

		/// The owning Element or owner namespace.
		Owner: String,

		/// The dialect name, e.g. `rest.assembly`.
		Dialect: String,

		/// The operation within the dialect, e.g. `capability`.
		Operation: String,

		/// The contract schema or Composite address.
		Schema: String,

		/// The schema version.
		Version: String,

		/// Accepted input kinds.
		Inputs: Vec<String>,

		/// Emitted output kinds.
		Outputs: Vec<String>,

		/// Capabilities required from other owners.
		Requires: Vec<String>,

		/// Capabilities provided to other owners.
		Provides: Vec<String>,

		/// The declaration site.
		Source: String,

		/// SHA-256 over the declaration's canonical text form.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		To_Export::Fn(Each).Check()?;

		Operational::Seal::Sealed::Fn(
			"export",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every export names its owner, dialect, operation, schema, version, lists and digest",
}

#[path = "Export/To_Export.rs"]
pub mod To_Export;

#[path = "Export/From_Export.rs"]
pub mod From_Export;

#[path = "Export/Digest_For.rs"]
pub mod Digest_For;
