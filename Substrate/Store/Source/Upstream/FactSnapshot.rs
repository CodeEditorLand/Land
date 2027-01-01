//! # LibraryStore::Upstream::FactSnapshot: the content-addressed manifest of the last Rest fact pass
//!
//! ## Contract
//!
//! - `FactSnapshot` rows MUST record the commit snapshot `Rest Inspect Fact`
//!   published with the last committed fact generation: schema, generator and
//!   version, upstream root/commit, scan coverage, the table digests of the
//!   staged fact files (empty once every fact table is a typed store row) and
//!   the side-pass input digests.
//! - The row key MUST be `Rest.Fact`.
//! - A row without a key MUST be refused.
//!
//! ## Limits
//!
//! - One row per fact generation; replaces the staged
//!   `Element/Rest/Generated/Fact/manifest.json`.

/// One table digest recorded in the fact snapshot.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct FactSnapshotTable {
	pub Rows: usize,

	pub SHA256: String,
}

Family! {

	FactSnapshot,

	Schema: "Land.Knowledge.FactSnapshot/dev",

	Table: Tabular::Storage::Table::Upstream::FactSnapshot::Const,

	Title: "FactSnapshots",

	Projection: "factSnapshot",

	Key_Mode: Summary,

	Field {
		/// Stable metadata key (`Rest.Fact`).
		Key: String,

		/// `land.fact-snapshot/1`.
		Schema: String,

		/// Generator name (`Rest Fact`).
		Generator: String,

		/// Generator version.
		Version: String,

		/// Upstream source root relative to the Land root.
		UpstreamRoot: String,

		/// Upstream product version from `<root>/package.json`.
		UpstreamVersion: String,

		/// Upstream git HEAD when known.
		UpstreamCommit: String,

		/// SHA-256 tree digest of `<root>/src`.
		UpstreamDigest: String,

		/// Candidate files the scan read and parsed.
		Scanned: usize,

		/// Candidate files the scan skipped.
		Skipped: usize,

		/// Staged table file name -> row count and digest.
		#[serde(default)]
		Tables: BBTreeMap<String, FactSnapshotTable>,

		/// Root-relative side-pass input path -> SHA-256.
		#[serde(default)]
		Inputs: BBTreeMap<String, String>,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a fact snapshot row needs a key"));
		}

		Ok(())
	},

	Message: "every fact snapshot row names its key, generator, upstream identity and input digests",
}

/// Active snapshot row key.
pub const Active_Key: &str = "Rest.Fact";

/// Versioned snapshot row key for one upstream version.
pub fn Version_Key(Version: &str) -> String {
	let Trimmed = Version.trim();

	if Trimmed.is_empty() {
		String::from("Rest.Fact@unknown")
	} else {
		format!("Rest.Fact@{Trimmed}")
	}
}

fn From_Row(Row: Type) -> Hosted::FactSnapshot::Manifest {
	Hosted::FactSnapshot::Manifest {
		Schema: Row.Schema,

		Generator: Row.Generator,

		Version: Row.Version,

		Upstream: Hosted::FactSnapshot::Upstream {
			Root: Row.UpstreamRoot,

			Version: Row.UpstreamVersion,

			Commit: Row.UpstreamCommit,

			Digest: Row.UpstreamDigest,

			Scanned: Row.Scanned,

			Skipped: Row.Skipped,
		},

		Tables: Row
			.Tables
			.into_iter()
			.map(|(Name, Table)| {
				(
					Name,
					Hosted::FactSnapshot::Table {
						Rows: Table.Rows,

						SHA256: Table.SHA256,
					},
				)
			})
			.collect(),

		Inputs: Row.Inputs,
	}
}

/// Read the active typed fact snapshot row as the shared `Hosted::FactSnapshot`
/// manifest value.
///
/// # Errors
///
/// Returns a message when the snapshot row is absent or a table cannot be
/// read.
pub fn Read_Manifest(
	Store: &std::path::Path,
) -> Result<Hosted::FactSnapshot::Manifest, String> {
	let Rows = Read(Store)?;

	let Row = Rows
		.iter()
		.find(|Each| Each.Key == Active_Key)
		.or_else(|| Rows.first())
		.cloned()
		.ok_or_else(|| {
			String::from(
				"fact snapshot row is absent from the store; run `Rest Inspect Fact`",
			)
		})?;

	Ok(From_Row(Row))
}

/// Read the archived snapshot row recorded for one upstream version.
///
/// # Errors
///
/// Returns a message when no row exists for `Version_Key(Version)`.
pub fn Read_Version_Manifest(
	Store: &std::path::Path,

	Version: &str,
) -> Result<Hosted::FactSnapshot::Manifest, String> {
	let Key = Version_Key(Version);

	let Row =
		Read(Store)?.into_iter().find(|Each| Each.Key == Key).ok_or_else(
			|| format!("fact snapshot row `{Key}` is absent from the store"),
		)?;

	Ok(From_Row(Row))
}

/// Every stored snapshot row (active and versioned) as shared manifest values.
///
/// # Errors
///
/// Returns a message when the table cannot be read.
pub fn List_Manifests(
	Store: &std::path::Path,
) -> Result<Vec<Hosted::FactSnapshot::Manifest>, String> {
	Ok(Read(Store)?.into_iter().map(From_Row).collect())
}

fn To_Row(Key: &str, Manifest: &Hosted::FactSnapshot::Manifest) -> Type {
	Type {
		Key: Key.to_string(),

		Schema: Manifest.Schema.clone(),

		Generator: Manifest.Generator.clone(),

		Version: Manifest.Version.clone(),

		UpstreamRoot: Manifest.Upstream.Root.clone(),

		UpstreamVersion: Manifest.Upstream.Version.clone(),

		UpstreamCommit: Manifest.Upstream.Commit.clone(),

		UpstreamDigest: Manifest.Upstream.Digest.clone(),

		Scanned: Manifest.Upstream.Scanned,

		Skipped: Manifest.Upstream.Skipped,

		Tables: Manifest
			.Tables
			.iter()
			.map(|(Name, Table)| {
				(
					Name.clone(),
					FactSnapshotTable {
						Rows: Table.Rows,

						SHA256: Table.SHA256.clone(),
					},
				)
			})
			.collect(),

		Inputs: Manifest.Inputs.clone(),
	}
}

/// Publish the shared `Hosted::FactSnapshot` manifest value as the active row,
/// plus an archived `Rest.Fact@<version>` row when the upstream version is
/// known; archived rows for other versions are preserved so old-version
/// overlays can compare them.
///
/// # Errors
///
/// Returns a message when the row cannot be written.
pub fn Write_Manifest(
	Store: &std::path::Path,

	Manifest: &Hosted::FactSnapshot::Manifest,
) -> Result<usize, String> {
	let Active = To_Row(Active_Key, Manifest);

	let Versioned_Key = if Manifest.Upstream.Version.trim().is_empty() {
		None
	} else {
		Some(Version_Key(&Manifest.Upstream.Version))
	};

	let mut Rows: Vec<Type> = Read(Store)
		.unwrap_or_default()
		.into_iter()
		.filter(|Row| {
			match &Versioned_Key {
				Some(Key) => Row.Key != Active_Key && Row.Key != *Key,

				None => Row.Key != Active_Key,
			}
		})
		.collect();

	Rows.push(Active);

	if let Some(Key) = &Versioned_Key {
		Rows.push(To_Row(Key, Manifest));
	}

	crate::Shard::Publish::Fn(
		Store,
		crate::Shard::Enum::StoreShardEnum::Upstream,
		|| Write(Store, &Rows),
	)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Tabular::Storage::Table;
