//! # LibraryStore::Reducer::Run::Manifest_Derive_From_Rails: derive manifests from the rails of every composition
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: for every composition runs
//!   `Rail::Reduce` and `Manifest::Derive_From_Rails`, writes the manifests,
//!   digests `Composition|Included|Forbidden` and appends a `Reduction` row.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Derive manifests from the rails of every composition.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Capabilities = crate::Capability::Read(Store)?;

	let Compositions = crate::Composition::Read(Store)?;

	let Routes = crate::Route::Read(Store)?;

	let Manifests:Vec<crate::Manifest::Type> = Compositions
		.iter()
		.map(|One| -> Result<crate::Manifest::Type, String> {
			let (Rails, _) = crate::Rail::Reduce(
				&Capabilities,

				&Compositions,

				&Routes,

				&One.ID,

				&[],
			)?;

			Ok(crate::Manifest::Derive_From_Rails(
				One,

				&Rails,

				&Capabilities,

				&Routes,
			))
		})
		.collect::<Result<_, _>>()?;

	crate::Manifest::Write(Store, &Manifests)?;

	let Digest = Projective::File::Digest_Of(
		&Manifests
			.iter()
			.map(|Each| {
				format!(
					"{}|{}|{}",

					Each.Composition,

					Each.Included.join(","),

					Each.Forbidden.join(",")
				)
			})
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Seq = crate::Reduction::Append(
		Store,

		"Manifest::Derive_From_Rails",

		&Digest,

		&[],
	)?;

	Ok(format!(
		"reduce Manifest::Derive_From_Rails -> {} manifest(s), \
		 reduction {:?}",
		Manifests.len(),

		Seq
	))
}
