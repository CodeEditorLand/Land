//! # LibraryStore::Lock: the sealed freeze set of one build variant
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

	Table: Lock,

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

		let Row = crate::Freeze::For_Variant(Store, &Each.Variant)?;

		if Row.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s) for variant `{}`",

				Each.ID,

				Each.Count,

				Row.len(),

				Each.Variant
			));
		}

		let Computed = crate::Freeze::Set_Digest(&Row);

		Operational::Seal::Sealed("lock", &Each.ID, &Each.Digest, &Computed)?;

		Ok(())
	},

	Message: "every lock names its id, variant, count, digest and derivation",
}

/// Seal one `Lock` row per variant that has freezes: `{Variant}/Current`
/// with the freeze count and `Freeze::Set_Digest`.
pub fn Seal(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let Freezes = crate::Freeze::Read(Store)?;

	let mut Variants:Vec<String> =
		Freezes.iter().map(|Each| Each.Variant.clone()).collect();

	Variants.sort();

	Variants.dedup();

	let mut Out:Vec<Type> = Vec::new();

	for Variant in Variants {
		let Row = crate::Freeze::For_Variant(Store, &Variant)?;

		Out.push(Type {
			Count:Row.len() as u32,
			Derivation:"Lock::Seal".to_string(),
			Digest:crate::Freeze::Set_Digest(&Row),
			ID:format!("{Variant}/Current"),
			Variant:Variant.clone(),
		});
	}

	Ok(Out)
}

/// Verify every `Lock` row against its variant's current freezes: a count or
/// digest mismatch is an error naming the lock.
pub fn Verify(Store:&std::path::Path) -> Result<(), String> {

	for Each in Read(Store)? {
		let Row = crate::Freeze::For_Variant(Store, &Each.Variant)?;

		if Row.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s)",

				Each.ID,

				Each.Count,

				Row.len()
			));
		}

		let Computed = crate::Freeze::Set_Digest(&Row);

		if Computed != Each.Digest {
			return Err(format!(
				"lock `{}` digest is stale ({Computed})",

				Each.ID
			));
		}
	}

	Ok(())
}
