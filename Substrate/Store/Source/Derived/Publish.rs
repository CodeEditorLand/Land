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
//!   row count remain identical to a full replace. The changed-key pass is the
//!   shared `Foundation::Family::Row_Diff::Apply` owner; the canonical digest
//!   and key order come from `Row_Diff::Plan::New` over
//!   `Hosted::Digest::Rows::Builder`.
//! - A kind whose stored row digest already equals the incoming canonical row
//!   digest MUST skip the row table entirely.
//! - `Write` MUST encode rows, compute each kind's digest plan and seal its
//!   metadata bytes before opening the transaction and MUST NOT hold the write
//!   lock while encoding or hashing. The per-kind encode/validate/digest step
//!   is pure and independent, so it runs concurrently on the shared rayon pool
//!   in kind order; the first failure in kind order is reported and the single
//!   redb write transaction remains the only writer.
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
pub fn Fn(Store: &Path, Rows: &[Row::DerivedRowType]) -> Result<usize, String> {
	let mut By_Kind: BBTreeMap<
		Kind::DerivedKindEnum,
		Vec<&Row::DerivedRowType>,
	> = BBTreeMap::new();

	for Row in Rows {
		Row.Validate()?;

		By_Kind.entry(Row.Kind).or_default().push(Row);
	}

	Write(Store, &By_Kind)
}

/// One kind's encoded rows, digest plan and sealed metadata bytes, computed
/// before the write transaction opens.
struct Kind_Write {
	Encoded: Vec<(String, Vec<u8>)>,

	Plan: Row_Diff::Plan,

	Metadata_Bytes: Vec<u8>,

	Digest_Bytes: Vec<u8>,
}

/// Replace the named kinds with the given rows in one transaction.
pub(super) fn Write(
	Store: &Path,

	By_Kind: &BBTreeMap<Kind::DerivedKindEnum, Vec<&Row::DerivedRowType>>,
) -> Result<usize, String> {
	// Every kind's schema validation, duplicate-key refusal, codec encode,
	// canonical digest plan and metadata bytes are pure and independent of the
	// other kinds and of the store, so they run concurrently on rayon's
	// work-stealing pool in kind order; the fold below keeps the lowest kind
	// order error and the single write transaction stays serial.
	let Entries: Vec<(&Kind::DerivedKindEnum, &Vec<&Row::DerivedRowType>)> =
		By_Kind.into_iter().collect();

	let Done:Vec<Result<(Kind::DerivedKindEnum, Kind_Write), String>> = Entries
		.par_iter()
		.map(|Entry:&(&Kind::DerivedKindEnum, &Vec<&Row::DerivedRowType>)| {
			let (Kind, Rows) = *Entry;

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

			// One key sort + canonical digest per kind, before the transaction
			// opens.
			let Plan = Row_Diff::Plan::New(&Encoded);

			let Row_Digest = Plan.Digest().to_string();

			let mut Provenance:BBTreeSet<&str> = BBTreeSet::new();

			for Row in Rows {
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

			let Metadata_Key = format!("Metadata/derived/{}", Kind.Name());

			let Digest_Key = format!("Metadata/derived/{}/digest", Kind.Name());

			let Metadata_Bytes = crate::Foundation::Metadata::Encode(
				&Metadata_Key,

				&Metadata,
			)
			.map_err(|Problem| {
				format!("encode derived metadata `{}`: {Problem}", Kind.Name())
			})?;

			let Digest_Bytes = crate::Foundation::Metadata::Encode(
				&Digest_Key,

				&serde_json::json!({ "Digest": Row_Digest }),
			)
			.map_err(|Problem| {
				format!("encode derived digest `{}`: {Problem}", Kind.Name())
			})?;

			Ok((
				*Kind,
				Kind_Write { Encoded, Plan, Metadata_Bytes, Digest_Bytes },
			))
		})
		.collect();

	let mut Write_By_Kind: BBTreeMap<Kind::DerivedKindEnum, Kind_Write> =
		BBTreeMap::new();

	for Each in Done {
		let (Kind, Each) = Each?;

		Write_By_Kind.insert(Kind, Each);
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

	for (Kind, Each) in &Write_By_Kind {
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
			Stored_Digest.as_deref() == Some(Each.Digest_Bytes.as_slice());

		if !Rows_Current {
			let mut Table =
				Write.open_table(Kind.Table()).map_err(|Problem| {
					format!("open derived table `{}`: {Problem}", Kind.Name())
				})?;

			Each.Plan.Apply(&mut Table, &Each.Encoded, false, None).map_err(
				|Problem| {
					format!("replace derived rows `{}`: {Problem}", Kind.Name())
				},
			)?;
		}

		if Stored_Metadata.as_deref() != Some(Each.Metadata_Bytes.as_slice()) {
			Metadata_Table
				.insert(Metadata_Key.as_str(), Each.Metadata_Bytes.as_slice())
				.map_err(|Problem| {
					format!("write `{Metadata_Key}`: {Problem}")
				})?;
		}

		if !Rows_Current {
			Metadata_Table
				.insert(Digest_Key.as_str(), Each.Digest_Bytes.as_slice())
				.map_err(|Problem| {
					format!("write `{Digest_Key}`: {Problem}")
				})?;
		}

		Total += Each.Encoded.len();
	}

	drop(Metadata_Table);

	Write
		.commit()
		.map_err(|Problem| format!("commit derived write: {Problem}"))?;

	Ok(Total)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use rayon::prelude::*;
use redb::{ReadableTable, ReadableTableMetadata};

use super::{Codec, Digest, Kind, Row, Schema};
use crate::Foundation::Family::Row_Diff;
