//! # LibraryStore::Interface::Dialect: one namespaced, versioned export vocabulary
//!
//! ## Contract
//!
//! - `Dialect` rows `{ Name, Version, Operations, Digest }` MUST be a valid
//!   `Composite::Vocabulary::Dialect::Dialect::DialectDialect` and carry the digest of
//!   their own text form.
//! - A row without a name, version, operation list or digest, a name without a
//!   namespace dot, a duplicate operation, or a stale digest MUST be refused.
//!
//! ## Limits
//!
//! - Stores descriptors only; conformance, resolution and projection belong to
//!   Exchange.
//! - The row is self-sealing; a changed row needs a changed digest.

Family! {

	Dialect,

	Schema: "Land.Knowledge.Dialect/dev",

	Table: Tabular::Storage::Table::Host::Surface::Dialect::Const,

	Title: "Dialects",

	Projection: "dialects",

	Field {
		/// Dialect name, e.g. `rest.assembly`.
		Name: String,

		/// Dialect version, e.g. `0.1`.
		Version: String,

		/// Closed operation names.
		Operations: Vec<String>,

		/// SHA-256 over the descriptor's canonical text form.
		Digest: String,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		To_Dialect::Fn(Each).Check()?;

		Operational::Seal::Sealed::Fn(
			"dialect",

			&Each.Name,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every dialect names its version, operations and digest",
}

#[path = "Dialect/To_Dialect.rs"]
pub mod To_Dialect;

#[path = "Dialect/From_Dialect.rs"]
pub mod From_Dialect;

#[path = "Dialect/Digest_For.rs"]
pub mod Digest_For;
