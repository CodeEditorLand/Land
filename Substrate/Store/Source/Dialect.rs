//! # LibraryStore::Dialect: one namespaced, versioned export vocabulary
//!
//! ## Contract
//!
//! - `Dialect` rows `{ Name, Version, Operations, Digest }` MUST be a valid
//!   `Composite::Dialect` and carry the digest of their own text form.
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

	Table: Dialect,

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
		To_Dialect(Each).Check()?;

		Operational::Seal::Sealed(
			"dialect",

			&Each.Name,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every dialect names its version, operations and digest",
}

/// The pure descriptor behind one store row.
pub fn To_Dialect(Each:&Type) -> Composite::Dialect::Dialect {
	Composite::Dialect::Dialect {
		Name:Each.Name.clone(),

		Version:Each.Version.clone(),

		Operations:Each.Operations.clone(),
	}
}

/// The store row for one pure descriptor, with its digest computed.
pub fn From_Dialect(Each:&Composite::Dialect::Dialect) -> Type {
	let mut Row = Type {
		Name:Each.Name.clone(),

		Version:Each.Version.clone(),

		Operations:Each.Operations.clone(),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	Row
}

/// SHA-256 over the descriptor's canonical text form.
pub fn Digest_For(Each:&Type) -> String { To_Dialect(Each).Digest() }
