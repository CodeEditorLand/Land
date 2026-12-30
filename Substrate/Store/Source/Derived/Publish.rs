//! # LibraryStore::Derived::Publish: replace derived rows and seal their metadata
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rows>) -> Result<usize, String>` MUST validate every row,
//!   refuse a duplicate key within a kind, replace each kind present in one
//!   redb write transaction, and write `Metadata/derived/<Kind>` plus
//!   `Metadata/derived/<Kind>/digest` in the same transaction.
//! - The replacement MUST insert only rows whose stored bytes differ and remove
//!   keys absent from the incoming rows; unchanged rows and unchanged metadata
//!   stay untouched while the canonical row digest, metadata bytes and returned
//!   row count remain identical to a full replace.
//! - A kind whose stored row digest already equals the incoming canonical row
//!   digest MUST skip the row table entirely.
//! - `Write` MUST encode rows before opening the transaction and MUST NOT hold
//!   the write lock while encoding.
//! - Rows are stored as `Codec::Encode` bytes; no JSON value is written for row
//!   data. The metadata rows follow the store's existing JSON metadata
//!   convention (`Schema`, `Scope: "global"`, `Digest`, `DigestAlgorithm`,
//!   `Rows`, `Provenance`).
//! - Every row MUST validate against its kind's declared schema
//!   (`Derived::Schema::Validate`) before it is encoded; an undeclared column
//!   or a wrong value shape is refused without opening the transaction.
//!
//! ## Limits
//!
//! - Replaces whole kinds, never individual keys; a partial update publishes
//!   the complete kind.
//! - Metadata provenance is the sorted set of row provenances, comma-joined.

/// Publish rows for every kind present, replacing each kind's table.
pub fn Fn(Store:&Path, Rows:&[Row::Type]) -> Result<usize, String> {

	let mut By_Kind:BBTreeMap<Kind::Enum, Vec<&Row::Type>> = BBTreeMap::new();

	for Row in Rows {
		Row.Validate()?;

		By_Kind.entry(Row.Kind).or_default().push(Row);
	}

	Write(Store, &By_Kind)
}

/// Replace the named kinds with the given rows in one transaction.
pub(super) fn Write(
	Store:&Path,

	By_Kind:&BBTreeMap<Kind::Enum, Vec<&Row::Type>>,
) -> Result<usize, String> {

	let mut Encoded_By_Kind:BBTreeMap<Kind::Enum, Vec<(String, Vec<u8>)>> =
		BBTreeMap::new();

	for (Kind, Rows) in By_Kind {
		let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

		let mut Encoded:Vec<(String, Vec<u8>)> = Vec::with_capacity(Rows.len());

		for Row in Rows {
			Schema::Validate::Fn(Row)?;

			if !Seen.insert(Row.Key.as_str()) {
				return Err(format!(
					"duplicate key `{}` in derived kind `{}`: a kind table holds one row per key",

					Row.Key,

					Kind.Name()
				));
			}

			Encoded.push((Row.Key.clone(), Codec::Encode(Row)?));
		}

		Encoded_By_Kind.insert(*Kind, Encoded);
	}

	let DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = DB
		.begin_write()
		.map_err(|Problem| format!("begin derived write: {Problem}"))?;

	let mut Metadata_Table = Write
		.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		)
		.map_err(|Problem| format!("open Metadata table: {Problem}"))?;

	let mut Total = 0usize;

	for (Kind, Encoded) in &Encoded_By_Kind {
		let Row_Digest = Digest::Rows(Encoded);

		let mut Provenance:BBTreeSet<&str> = BBTreeSet::new();

		for Row in By_Kind.get(Kind).map(|Each| Each.as_slice()).unwrap_or(&[])

		{
			Provenance.insert(Row.Provenance.as_str());
		}

		let Metadata = serde_json::json!({
			"Digest": Row_Digest,
			"DigestAlgorithm": Digest::Algorithm,
			"Provenance": Provenance.into_iter().collect::<Vec<_>>().join(","),
			"Rows": Encoded.len(),
			"Schema": Kind.Schema(),
			"Scope": "global",
		});

		let Metadata_Bytes =
			serde_json::to_vec(&Metadata).map_err(|Problem| {
				format!("encode derived metadata `{}`: {Problem}", Kind.Name())
			})?;

		let Digest_Bytes =
			serde_json::to_vec(&Row_Digest).map_err(|Problem| {
				format!("encode derived digest `{}`: {Problem}", Kind.Name())
			})?;

		let Metadata_Key = format!("Metadata/derived/{}", Kind.Name());

		let Digest_Key = format!("Metadata/derived/{}/digest", Kind.Name());

		let Stored_Metadata = match Metadata_Table
			.get(Metadata_Key.as_str())
			.map_err(|Problem| format!("read `{Metadata_Key}`: {Problem}"))?
		{
			Some(Existing) => Some(Existing.value().to_vec()),

			None => None,
		};

		let Stored_Digest = match Metadata_Table
			.get(Digest_Key.as_str())
			.map_err(|Problem| format!("read `{Digest_Key}`: {Problem}"))?
		{
			Some(Existing) => Some(Existing.value().to_vec()),

			None => None,
		};

		let Rows_Current =
			Stored_Digest.as_deref() == Some(Digest_Bytes.as_slice());

		if !Rows_Current {
			let mut Table =
				Write.open_table(Kind.Table()).map_err(|Problem| {
					format!("open derived table `{}`: {Problem}", Kind.Name())
				})?;

			let Incoming:BBTreeSet<&str> =
				Encoded.iter().map(|(Key, _)| Key.as_str()).collect();

			let Existing_Count = Table.len().map_err(|Problem| {
				format!("count derived rows `{}`: {Problem}", Kind.Name())
			})?;

			let mut Missing = 0usize;

			for (Key, Bytes) in Encoded {
				let (Unchanged, Found) =
					match Table.get(Key.as_str()).map_err(|Problem| {
						format!("read derived row `{Key}`: {Problem}")
					})? {
						Some(Existing) => {
							(Existing.value() == Bytes.as_slice(), true)
						},

						None => (false, false),
					};

				if !Unchanged {
					Table.insert(Key.as_str(), Bytes.as_slice()).map_err(
						|Problem| {
							format!("write derived row `{Key}`: {Problem}")
						},
					)?;
				}

				if !Found {
					Missing += 1;
				}
			}

			// Every incoming key already existed and the counts agree, so the
			// key sets are equal and no stale key can exist.
			if Missing > 0 || Existing_Count as usize != Encoded.len() {
				Table.retain(|Key, _| Incoming.contains(Key)).map_err(
					|Problem| {
						format!(
							"remove stale derived rows `{}`: {Problem}",

							Kind.Name()
						)
					},
				)?;
			}
		}

		if Stored_Metadata.as_deref() != Some(Metadata_Bytes.as_slice()) {
			Metadata_Table
				.insert(Metadata_Key.as_str(), Metadata_Bytes.as_slice())
				.map_err(|Problem| {
					format!("write `{Metadata_Key}`: {Problem}")
				})?;
		}

		if !Rows_Current {
			Metadata_Table
				.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())
				.map_err(|Problem| {
					format!("write `{Digest_Key}`: {Problem}")
				})?;
		}

		Total += Encoded.len();
	}

	drop(Metadata_Table);

	Write
		.commit()
		.map_err(|Problem| format!("commit derived write: {Problem}"))?;

	Ok(Total)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use redb::{ReadableTable, ReadableTableMetadata};

use super::{Codec, Digest, Kind, Row, Schema};
