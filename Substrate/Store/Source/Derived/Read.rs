//! # LibraryStore::Derived::Read: read typed derived rows back from redb
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Kind>) -> Result<Vec<Row::DerivedRowType>, String>` MUST
//!   open the store read-only, verify `Metadata/derived/<Kind>` schema, decode
//!   every row with `Codec::Decode`, verify the stored key equals `Row.Key`,
//!   verify the stored row count and digest when the metadata carries them, and
//!   return rows sorted by key.
//! - `Snapshot::Fn(<Store>)` MUST open the store read-only once and hold one
//!   `ReadOnlyDatabase`/`ReadTransaction` for every kind read through the
//!   snapshot; `Read::Fn` is its one-kind wrapper.
//! - An absent table with absent metadata yields an empty vector; rows without
//!   metadata or metadata with a different schema are refused.
//! - A stored schema version behind the declared version MUST migrate in memory
//!   through `Derived::Migration::Steps` and validate against the declared
//!   schema; a version ahead of the declared one, or a gap with no migration
//!   step, MUST be refused. A metadata row without `Digest` or
//!   `DigestAlgorithm` is legacy and stays readable; an unknown
//!   `DigestAlgorithm` or a digest/row-count mismatch MUST be refused.
//! - `All::Fn(<Store>) -> Result<Vec<Row::DerivedRowType>, String>` MUST load
//!   every kind in one read-only open.
//!
//! ## Limits
//!
//! - Reads the whole kind; no range or filter API (use `View` for in-memory
//!   indexes).

pub mod All;

pub mod Snapshot;

/// Read one derived kind, sorted by key.
pub fn Fn(
	Store: &Path,

	Kind: Kind::DerivedKindEnum,
) -> Result<Vec<Row::DerivedRowType>, String> {
	Snapshot::Fn(Store)?.Read(Kind)
}

/// Read one kind from an already-open read transaction.
pub(super) fn Read_Kind(
	Read: &redb::ReadTransaction,

	Kind: Kind::DerivedKindEnum,
) -> Result<Vec<Row::DerivedRowType>, String> {
	let Metadata_Key = format!("Metadata/derived/{}", Kind.Name());

	let Metadata_Bytes = match Read.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
	) {
		Ok(Table) => {
			Table
				.get(Metadata_Key.as_str())
				.map_err(|Problem| format!("read `{Metadata_Key}`: {Problem}"))?
				.map(|Guard| Guard.value().to_vec())
		},

		Err(redb::TableError::TableDoesNotExist(_)) => None,

		Err(Problem) => {
			return Err(format!("open Metadata table: {Problem}"));
		},
	};

	let mut Stored_Version: Option<u32> = None;

	let mut Metadata_Digest: Option<String> = None;

	let mut Metadata_Rows: Option<u64> = None;

	let mut Metadata_Checked = false;

	if let Some(Bytes) = Metadata_Bytes {
		let Metadata: serde_json::Value =
			crate::Foundation::Metadata::Decode(&Bytes).map_err(|Problem| {
				format!("decode `{Metadata_Key}`: {Problem}")
			})?;

		let Stored =
			Metadata.get("Schema").and_then(|Each| Each.as_str()).unwrap_or("");

		let Expected = Kind.Schema();

		if Stored != Expected.as_str() {
			let Current = Schema::For::Fn(Kind).Version;

			let Version = Migration::Version::Fn(Kind, Stored)?;

			if Version > Current {
				return Err(format!(
					"derived kind `{}` metadata schema `{Stored}` is newer than `{Expected}`",
					Kind.Name()
				));
			}

			if Version < Current {
				let Steps = Migration::Steps::Fn(Kind, Version, Current)?;

				if Steps.is_empty() {
					return Err(format!(
						"derived kind `{}` metadata schema `{Stored}` is behind `{Expected}` and has no migration step",
						Kind.Name()
					));
				}

				Stored_Version = Some(Version);
			} else {
				return Err(format!(
					"derived kind `{}` metadata schema `{Stored}` is not `{Expected}`",
					Kind.Name()
				));
			}
		}

		if let Some(Algorithm) =
			Metadata.get("DigestAlgorithm").and_then(|Each| Each.as_str())
		{
			if Algorithm != Digest::Algorithm {
				return Err(format!(
					"derived kind `{}` metadata digest algorithm `{Algorithm}` is not `{}`",
					Kind.Name(),
					Digest::Algorithm
				));
			}
		}

		Metadata_Digest = Metadata
			.get("Digest")
			.and_then(|Each| Each.as_str())
			.map(|Each| Each.to_string());

		Metadata_Rows = Metadata.get("Rows").and_then(|Each| Each.as_u64());

		Metadata_Checked = true;
	}

	let mut Out: Vec<Row::DerivedRowType> =
		Vec::with_capacity(Metadata_Rows.unwrap_or(0).min(1 << 20) as usize);

	let mut Hasher = Hosted::Digest::Rows::Builder::New();

	match Read.open_table(Kind.Table()) {
		Ok(Table) => {
			for Each in Table.iter().map_err(|Problem| {
				format!("iterate derived table `{}`: {Problem}", Kind.Name())
			})? {
				let (Key_Guard, Bytes_Guard) = Each.map_err(|Problem| {
					format!("read derived table `{}`: {Problem}", Kind.Name())
				})?;

				let Key = Key_Guard.value();

				let Raw = Bytes_Guard.value();

				let Row = Codec::Decode(Raw).map_err(|Problem| {
					format!(
						"derived table `{}` row `{}`: {Problem}",
						Kind.Name(),
						Key
					)
				})?;

				if Row.Kind != Kind {
					return Err(format!(
						"derived table `{}` holds a `{}` row at `{}`",
						Kind.Name(),
						Row.Kind.Name(),
						Key
					));
				}

				if Row.Key.as_str() != Key {
					return Err(format!(
						"derived table `{}` key `{}` does not match row key `{}`",
						Kind.Name(),
						Key,
						Row.Key
					));
				}

				if Metadata_Digest.is_some() {
					Hasher.Row(Key, Raw);
				}

				Out.push(Row);
			}
		},

		Err(redb::TableError::TableDoesNotExist(_)) => {},

		Err(Problem) => {
			return Err(format!(
				"open derived table `{}`: {Problem}",
				Kind.Name()
			));
		},
	}

	if !Out.is_empty() && !Metadata_Checked {
		return Err(format!(
			"derived kind `{}` has {} row(s) but no `{Metadata_Key}` metadata",
			Kind.Name(),
			Out.len()
		));
	}

	if Metadata_Checked {
		if let Some(Expected_Rows) = Metadata_Rows {
			if Expected_Rows != Out.len() as u64 {
				return Err(format!(
					"derived kind `{}` metadata rows {Expected_Rows} does not match {} stored row(s)",
					Kind.Name(),
					Out.len()
				));
			}
		}

		if let Some(Stored_Digest) = &Metadata_Digest {
			let Computed = Hasher.Finish();

			if Stored_Digest != &Computed {
				return Err(format!(
					"derived kind `{}` metadata digest `{Stored_Digest}` does not match stored rows `{Computed}`",
					Kind.Name()
				));
			}
		}
	}

	if let Some(Version) = Stored_Version {
		let Current = Schema::For::Fn(Kind).Version;

		let Steps = Migration::Steps::Fn(Kind, Version, Current)?;

		for Row in &mut Out {
			Migration::Transform::Fn(Row, &Steps)?;

			Schema::Validate::Fn(Row)?;
		}
	}

	Ok(Out)
}

use std::path::Path;

use redb::ReadableTable;

use super::{Codec, Digest, Kind, Migration, Row, Schema};
