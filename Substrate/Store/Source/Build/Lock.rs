//! # LibraryStore::Build::Lock: the sealed freeze set of one build variant
//!
//! ## Contract
//!
//! - `Lock` rows `{ ID, Variant, Count, Digest, Derivation }` MUST record the
//!   freeze count and `Freeze::Set_Digest` for one variant.
//! - `Validate` MUST recompute count and set digest from the store's `Freeze`
//!   rows and refuse a lock that no longer matches.
//! - A lock without id, variant or digest MUST be refused; a count or digest
//!   mismatch MUST be refused by name.
//!
//! ## Limits
//!
//! - The `Freeze` rows hold constants; the `Lock` row is the receipt pinning
//!   them.
//! - Re-lock after changing a freeze; no silent drift.

Family! {

	Lock,

	Schema: "Land.Knowledge.Lock/dev",

	Table: Tabular::Storage::Table::Foundation::Store::Lock::Const,

	Title: "Locks",

	Projection: "locks",

	Key_Mode: Summary,

	Scope_By: Variant,

	Field {
		/// The lock id (`Variant/Profile`).
		ID: String,

		/// The build variant whose freezes are locked.
		Variant: String,

		/// Number of freezes in the locked set.
		Count: u32,

		/// SHA-256 over the frozen set (`Freeze::Set_Digest`).
		Digest: String,

		/// What produced the lock (`Maintain`, `Rest`, a profile name).
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Variant.is_empty() || Each.Digest.is_empty() {
			return Err(String::from(
				"a lock needs an id, a variant and a digest",
			));
		}

		S!(Guard(
			Each.ID.starts_with(&format!("{}/", Each.Variant)),

			format!(
				"lock id `{}` must start with `{}/`",

				Each.ID, Each.Variant
			)
		));

		let Row = crate::Build::Freeze::For_Variant::Fn(Store, &Each.Variant)?;

		if Row.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s) for variant `{}`",

				Each.ID,

				Each.Count,

				Row.len(),

				Each.Variant
			));
		}

		let Computed = crate::Build::Freeze::Set_Digest::Fn(&Row);

		Operational::Seal::Sealed::Fn("lock", &Each.ID, &Each.Digest, &Computed)?;

		Ok(())
	},

	Message: "every lock names its id, variant, count, digest and derivation",
}

pub mod Seal;

pub mod Verify;

