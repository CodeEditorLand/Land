//! # LibraryStore::Flow::Reducer::Run::Reduce::Manifest_Derive_From_Rails: derive manifests from the rails of every composition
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

/// Derive manifests from the rails of every composition.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Compositions = crate::Contract::Composition::Read(Store)?;

	let Routes = crate::Contract::Route::Read(Store)?;

	let Manifests:Vec<crate::Build::Manifest::Type> = Compositions
		.iter()
		.map(|One| -> Result<crate::Build::Manifest::Type, String> {
			let (Rails, _) = crate::Flow::Rail::Reduce::Fn(
				&Capabilities,

				&Compositions,

				&Routes,

				&One.ID,

				&[],
			)?;

			Ok(crate::Build::Manifest::Derive_From_Rails::Fn(
				One,

				&Rails,

				&Capabilities,

				&Routes,
			))
		})
		.collect::<Result<_, _>>()?;

	crate::Build::Manifest::Write(Store, &Manifests)?;

	let Digest = Projective::File::Digest_Of::Fn(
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

	Ok(format!(
		"reduce Manifest::Derive_From_Rails -> {} manifest(s), \
		 reduction {:?}",
		Manifests.len(),

		crate::Flow::Reduction::Append::Fn(
			Store,

			"Manifest::Derive_From_Rails",

			&Digest,

			&[],
		)?
	))
}

use std::path::Path;
