//! # LibraryStore::Derived::Audit: read-only derived schema, digest and orphan report
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<String>, String>` MUST open the store read-only
//!   and report every derived problem it can see without writing: rows without
//!   metadata, metadata without its kind table, schema drift, an unknown digest
//!   algorithm, a digest or row-count mismatch, a row that does not decode or
//!   names another kind or key, orphan derived metadata rows and retired
//!   `Derived*` tables; a healthy store yields an empty vector.
//! - Family projection schema drift from `Build::Migration::Drift` MUST be
//!   reported too, so one audit covers both halves of the store.
//! - Every derived kind MUST be audited concurrently over one read-only
//!   transaction on native targets through `Hosted::Execution::Rayon::Map`
//!   (wasm keeps the sequential loop); per-kind reports are folded in
//!   `Kind::All()` order so messages and the first error are identical to a
//!   sequential pass.
//!
//! ## Limits
//!
//! - Report only; `Derived::Repair` and `Derived::Collect` fix what they own,
//!   and a schema version behind the declared one is reported as pending
//!   migration, not fixed here.

/// Every derived (and family projection) problem found without writing.
pub fn Fn(Store: &Path) -> Result<Vec<String>, String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Inner
		.begin_read()
		.map_err(|Problem| format!("begin audit read: {Problem}"))?;

	let mut Out: Vec<String> = Vec::new();

	let Table_Names: BBTreeSet<String> = Read
		.list_tables()
		.map_err(|Problem| format!("list audit tables: {Problem}"))?
		.map(|Each| Each.name().to_string())
		.collect();

	let Metadata_Key = "Metadata/derived/";

	let mut Metadata_Keys: Vec<String> = Vec::new();

	if Table_Names.contains("Metadata") {
		let Metadata = Read
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

		for Each in Metadata
			.iter()
			.map_err(|Problem| format!("iterate Metadata table: {Problem}"))?
		{
			let (Key, _) = Each
				.map_err(|Problem| format!("read Metadata table: {Problem}"))?;

			let Key = Key.value().to_string();

			if Key.starts_with(Metadata_Key) {
				Metadata_Keys.push(Key);
			}
		}
	}

	// Every derived kind is audited independently over the one read-only
	// transaction (redb read transactions allow concurrent readers, as in
	// Derived::Read::All): decode, validate and hash each kind's rows, check
	// its metadata, and return that kind's problems. Native targets run the
	// kinds concurrently on the shared Hosted Rayon pool (wasm sequential) and
	// the results are folded in Kind::All() order below, so the report messages
	// and the first error are identical to the sequential pass.
	let Audit_Kind =
		|Kind: &Kind::DerivedKindEnum| -> Result<Vec<String>, String> {
			let mut Local: Vec<String> = Vec::new();

			let Key = format!("Metadata/derived/{}", Kind.Name());

			let Metadata_Bytes = if Table_Names.contains("Metadata") {
				let Metadata = Read
				.open_table(
					Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
				)
				.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

				Metadata
					.get(Key.as_str())
					.map_err(|Problem| format!("read `{Key}`: {Problem}"))?
					.map(|Guard| Guard.value().to_vec())
			} else {
				None
			};

			let mut Rows_Count = 0usize;

			let mut Hasher = Hosted::Digest::Rows::Builder::New();

			if Table_Names.contains(&Kind.Table().name().to_string()) {
				let Table =
					Read.open_table(Kind.Table()).map_err(|Problem| {
						format!(
							"open derived table `{}`: {Problem}",
							Kind.Name()
						)
					})?;

				for Each in Table.iter().map_err(|Problem| {
					format!(
						"iterate derived table `{}`: {Problem}",
						Kind.Name()
					)
				})? {
					let (Key_Guard, Bytes_Guard) = Each.map_err(|Problem| {
						format!(
							"read derived table `{}`: {Problem}",
							Kind.Name()
						)
					})?;

					let Row_Key = Key_Guard.value();

					let Raw = Bytes_Guard.value();

					match Codec::Decode_View(Raw) {
						Ok(Row) => {
							if Row.Kind != *Kind {
								Local.push(format!(
									"derived table `{}` holds a `{}` row at `{Row_Key}`",
									Kind.Name(),
									Row.Kind.Name()
								));
							}

							if Row.Key != Row_Key {
								Local.push(format!(
									"derived table `{}` key `{Row_Key}` does not match row key `{}`",
									Kind.Name(),
									Row.Key
								));
							}

							if let Err(Problem) =
								Schema::Validate::Inspect(&Row)
							{
								Local.push(format!(
									"derived kind `{}` row `{Row_Key}`: {Problem}",
									Kind.Name()
								));
							}
						},

						Err(Problem) => {
							Local.push(format!(
								"derived table `{}` row `{Row_Key}` does not decode: {Problem}",
								Kind.Name()
							))
						},
					}

					Rows_Count += 1;

					Hasher.Row(Row_Key, Raw);
				}
			}

			match Metadata_Bytes {
				None => {
					if Rows_Count > 0 {
						Local.push(format!(
							"derived kind `{}` has {} row(s) without `{Key}` metadata",
							Kind.Name(),
							Rows_Count
						));
					}
				},

				Some(Bytes) => {
					match crate::Foundation::Metadata::Decode(&Bytes) {
						Err(Problem) => {
							Local.push(format!(
								"derived kind `{}` metadata does not decode: {Problem}",
								Kind.Name()
							))
						},

						Ok(Metadata) => {
							let Stored = Metadata
								.get("Schema")
								.and_then(|Each| Each.as_str())
								.unwrap_or("");

							let Current_Schema = Kind.Schema();

							if Stored != Current_Schema.as_str() {
								Local.push(format!(
									"derived kind `{}` schema drift: stored `{Stored}` current `{}`",
									Kind.Name(),
									Current_Schema
								));
							}

							if let Some(Algorithm) = Metadata
								.get("DigestAlgorithm")
								.and_then(|Each| Each.as_str())
							{
								if Algorithm != Digest::Algorithm {
									Local.push(format!(
										"derived kind `{}` digest algorithm `{Algorithm}` is not `{}`",
										Kind.Name(),
										Digest::Algorithm
									));
								}
							}

							if let Some(Expected) = Metadata
								.get("Rows")
								.and_then(|Each| Each.as_u64())
							{
								if Expected != Rows_Count as u64 {
									Local.push(format!(
									"derived kind `{}` metadata rows {Expected} does not match {} stored row(s)",

									Kind.Name(),

									Rows_Count
								));
								}
							}

							if let Some(Stored_Digest) = Metadata
								.get("Digest")
								.and_then(|Each| Each.as_str())
							{
								let Computed = Hasher.Finish();

								if Stored_Digest != Computed.as_str() {
									Local.push(format!(
									"derived kind `{}` metadata digest `{Stored_Digest}` does not match stored rows `{Computed}`",

									Kind.Name()
								));
								}
							}
						},
					}
				},
			}

			Ok(Local)
		};

	let Kinds = Kind::All();

	#[cfg(not(target_family = "wasm"))]
	let Audited: Vec<Result<Vec<String>, String>> =
		Hosted::Execution::Rayon::Map(&Kinds[..], |Kind| Audit_Kind(Kind));

	#[cfg(target_family = "wasm")]
	let Audited: Vec<Result<Vec<String>, String>> =
		Kinds.iter().map(|Kind| Audit_Kind(Kind)).collect();

	for Each in Audited {
		Out.extend(Each?);
	}

	for Key in &Metadata_Keys {
		let Suffix = &Key[Metadata_Key.len()..];

		let Label = Suffix.strip_suffix("/digest").unwrap_or(Suffix);

		if !Kind::All().into_iter().any(|Each| Each.Name() == Label) {
			Out.push(format!("orphan metadata `{Key}` has no derived kind"));
		}
	}

	for Name in &Table_Names {
		if Name.starts_with("Derived")
			&& !Kind::All()
				.into_iter()
				.any(|Each| Each.Table().name() == Name.as_str())
		{
			Out.push(format!(
				"orphan derived table `{Name}` has no derived kind"
			));
		}
	}

	for (Family, Stored, Current) in crate::Build::Migration::Drift::Fn(Store)?
	{
		Out.push(format!(
			"family `{Family}` schema drift: stored `{Stored}` current `{Current}`"
		));
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use redb::{ReadableDatabase, ReadableTable, TableHandle};

use super::{Codec, Digest, Kind, Schema};
