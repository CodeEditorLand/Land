//! # LibraryStore::Shard::Verify: cross-shard consistency without writing
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Mismatch>, String>` checks every registered
//!   family resolves to a declared shard, every shard has at least one family,
//!   every shard has a manifest row, and each manifest's shard name, family
//!   count and digest match the shard's content digest (`Digest::Fn`).
//! - The whole check holds one shared read scope, so every table digest and
//!   metadata lookup runs in one read transaction; inside an active write
//!   transaction it joins that transaction.
//! - An empty result means the partition and every sealed shard are consistent.
//!
//! ## Limits
//!
//! - Read-only; repair is `Seal::All::Fn` / `Migrate::Fn` after the rows are
//!   corrected.

/// One cross-shard consistency finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
	pub Shard: String,

	pub Family: String,

	pub Reason: String,
}

/// Verify the shard partition and every sealed shard manifest.
pub fn Fn(Store: &Path) -> Result<Vec<Mismatch>, String> {
	let _Scope = crate::Foundation::Family::Snapshot::Read_Scope::Enter(Store)?;

	let mut Out: Vec<Mismatch> = Vec::new();

	for Descriptor in crate::Foundation::Family::All::Fn() {
		if let Err(Why) = super::Of::Family(&Descriptor) {
			Out.push(Mismatch {
				Shard: String::new(),

				Family: Descriptor.Name(),

				Reason: Why,
			});
		}
	}

	for Shard in super::All::Fn() {
		let Name = Shard.Name().to_string();

		let Members = super::Member::Count(Shard);

		if Members == 0 {
			Out.push(Mismatch {
				Shard: Name,

				Family: String::new(),

				Reason: String::from("shard has no families"),
			});

			continue;
		}

		let Computed = super::Digest::Fn(Store, Shard)?;

		match super::Manifest::Read::Fn(Store, Shard)? {
			None => {
				Out.push(Mismatch {
					Shard: Name,

					Family: String::new(),

					Reason: String::from("missing shard manifest"),
				})
			},

			Some(Stored) => {
				if Stored.Shard != Name {
					Out.push(Mismatch {
						Shard: Name.clone(),

						Family: String::new(),

						Reason: format!(
							"manifest names shard `{}`",
							Stored.Shard
						),
					});
				}

				if Stored.Families != Members {
					Out.push(Mismatch {
						Shard: Name.clone(),

						Family: String::new(),

						Reason: format!(
							"sealed families={} actual={Members}",
							Stored.Families
						),
					});
				}

				if Stored.Digest != Computed {
					Out.push(Mismatch {
						Shard: Name,

						Family: String::new(),

						Reason: format!(
							"sealed={} actual={Computed}",
							Stored.Digest
						),
					});
				}
			},
		}
	}

	Ok(Out)
}

use std::path::Path;
