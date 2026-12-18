//! # Store::Lock: the sealed freeze set of one build variant
//!
//! ## What this is
//!
//! `Lock` rows: `{ Id, Variant, Count, Digest, Derivation }` - one record per
//! frozen variant: how many `Freeze` rows it locked, the `Freeze::Set_Digest`
//! of that set, and what produced the lock. `Validate` recomputes the count
//! and the set digest from the store's `Freeze` rows, so a lock that no longer
//! matches its variant's freezes is refused at write.
//!
//! ## Why it exists
//!
//! A final build freezes a variant: product fields, folder names, platform
//! detection and folded defines become constants. The `Freeze` rows hold the
//! constants; the `Lock` row is the receipt that pins them (count + set
//! digest). A consumer reads one row to know which variant is frozen and can
//! verify the seal against the freezes; a build-twice check compares the
//! digest; a lock that drifts from its freezes cannot be written.
//!
//! ## What it refuses
//!
//! - A lock without id, variant or digest: refused.
//! - A count or digest that does not match the variant's current freezes:
//!   refused by name (re-lock after changing a freeze).

Family! {

	Lock,

	Schema: "Land.Knowledge.Lock/dev",

	Table: Lock,

	Title: "Locks",

	Projection: "locks",

	Keys: Summary,

	Scope_By: Variant,

	Fields {
		/// The lock id (`Variant/Profile`).
		Id: String,

		/// The build variant whose freezes are locked.
		Variant: String,

		/// Number of freezes in the locked set.
		Count: u32,

		/// SHA-256 over the frozen set (`Freeze::Set_Digest`).
		Digest: String,

		/// What produced the lock (`Maintain`, `Rest`, a profile name).
		Derivation: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Variant.is_empty() || Each.Digest.is_empty() {
			return Err(String::from(
				"a lock needs an id, a variant and a digest",
			));
		}

		if !Each.Id.starts_with(&format!("{}/", Each.Variant)) {
			return Err(format!(
				"lock id `{}` must start with `{}/`",

				Each.Id, Each.Variant
			));
		}

		let Rows = crate::Freeze::For_Variant(Store, &Each.Variant)?;

		if Rows.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s) for variant `{}`",

				Each.Id,

				Each.Count,

				Rows.len(),

				Each.Variant
			));
		}

		let Computed = crate::Freeze::Set_Digest(&Rows);

		if Each.Digest != Computed {
			return Err(format!(
				"lock `{}` digest does not match the frozen set ({Computed})",

				Each.Id
			));
		}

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
		let Rows = crate::Freeze::For_Variant(Store, &Variant)?;

		Out.push(Type {
			Id:format!("{Variant}/Current"),
			Variant:Variant.clone(),
			Count:Rows.len() as u32,
			Digest:crate::Freeze::Set_Digest(&Rows),
			Derivation:"Lock::Seal".to_string(),
		});
	}

	Ok(Out)
}

/// Verify every `Lock` row against its variant's current freezes: a count or
/// digest mismatch is an error naming the lock.
pub fn Verify(Store:&std::path::Path) -> Result<(), String> {
	for Each in Read(Store)? {
		let Rows = crate::Freeze::For_Variant(Store, &Each.Variant)?;

		if Rows.len() != Each.Count as usize {
			return Err(format!(
				"lock `{}` count {} != {} freeze(s)",
				Each.Id,
				Each.Count,
				Rows.len()
			));
		}

		let Computed = crate::Freeze::Set_Digest(&Rows);

		if Computed != Each.Digest {
			return Err(format!(
				"lock `{}` digest is stale ({Computed})",
				Each.Id
			));
		}
	}

	Ok(())
}
