//! # LibraryStore::Export: one Element-agnostic export record
//!
//! ## Contract
//!
//! - `Export` rows `{ ID, Owner, Dialect, Operation, Schema, Version, Inputs,
//!   Outputs, Requires, Provides, Source, Digest }` MUST be a valid
//!   `Composite::Export` and carry the digest of their own text form.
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

	Table: Export,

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
		To_Export(Each).Check()?;

		Operational::Seal::Sealed(
			"export",

			&Each.ID,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every export names its owner, dialect, operation, schema, version, lists and digest",
}

/// The pure declaration behind one store row.
pub fn To_Export(Each:&Type) -> Composite::Export::Export {
	Composite::Export::Export {
		ID:Each.ID.clone(),

		Owner:Each.Owner.clone(),

		Dialect:Each.Dialect.clone(),

		Operation:Each.Operation.clone(),

		Schema:Each.Schema.clone(),

		Version:Each.Version.clone(),

		Inputs:Each.Inputs.clone(),

		Outputs:Each.Outputs.clone(),

		Requires:Each.Requires.clone(),

		Provides:Each.Provides.clone(),

		Source:Each.Source.clone(),
	}
}

/// The store row for one pure declaration, with its digest computed.
pub fn From_Export(Each:&Composite::Export::Export) -> Type {
	let mut Row = Type {
		ID:Each.ID.clone(),

		Owner:Each.Owner.clone(),

		Dialect:Each.Dialect.clone(),

		Operation:Each.Operation.clone(),

		Schema:Each.Schema.clone(),

		Version:Each.Version.clone(),

		Inputs:Each.Inputs.clone(),

		Outputs:Each.Outputs.clone(),

		Requires:Each.Requires.clone(),

		Provides:Each.Provides.clone(),

		Source:Each.Source.clone(),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	Row
}

/// SHA-256 over the declaration's canonical text form.
pub fn Digest_For(Each:&Type) -> String { To_Export(Each).Digest() }
