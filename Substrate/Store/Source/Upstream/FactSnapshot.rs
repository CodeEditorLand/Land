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
	pub Rows:usize,

	pub SHA256:String,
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

/// Read the typed fact snapshot row as the shared `Hosted::FactSnapshot`
/// manifest value.
///
/// # Errors
///
/// Returns a message when the snapshot row is absent or a table cannot be
/// read.
pub fn Read_Manifest(
	Store:&std::path::Path,
) -> Result<Hosted::FactSnapshot::Manifest, String> {
	let Row = Read(Store)?.into_iter().next().ok_or_else(|| {
		String::from(
			"fact snapshot row is absent from the store; run `Rest Inspect Fact`",
		)
	})?;

	Ok(Hosted::FactSnapshot::Manifest {
		Schema:Row.Schema,

		Generator:Row.Generator,

		Version:Row.Version,

		Upstream:Hosted::FactSnapshot::Upstream {
			Root:Row.UpstreamRoot,

			Version:Row.UpstreamVersion,

			Commit:Row.UpstreamCommit,

			Digest:Row.UpstreamDigest,

			Scanned:Row.Scanned,

			Skipped:Row.Skipped,
		},

		Tables:Row
			.Tables
			.into_iter()
			.map(|(Name, Table)| {
				(
					Name,
					Hosted::FactSnapshot::Table {
						Rows:Table.Rows,

						SHA256:Table.SHA256,
					},
				)
			})
			.collect(),

		Inputs:Row.Inputs,
	})
}

/// Publish the shared `Hosted::FactSnapshot` manifest value as the typed fact
/// snapshot row.
///
/// # Errors
///
/// Returns a message when the row cannot be written.
pub fn Write_Manifest(
	Store:&std::path::Path,

	Manifest:&Hosted::FactSnapshot::Manifest,
) -> Result<usize, String> {
	let Row = Type {
		Key:String::from("Rest.Fact"),

		Schema:Manifest.Schema.clone(),

		Generator:Manifest.Generator.clone(),

		Version:Manifest.Version.clone(),

		UpstreamRoot:Manifest.Upstream.Root.clone(),

		UpstreamVersion:Manifest.Upstream.Version.clone(),

		UpstreamCommit:Manifest.Upstream.Commit.clone(),

		UpstreamDigest:Manifest.Upstream.Digest.clone(),

		Scanned:Manifest.Upstream.Scanned,

		Skipped:Manifest.Upstream.Skipped,

		Tables:Manifest
			.Tables
			.iter()
			.map(|(Name, Table)| {
				(
					Name.clone(),
					FactSnapshotTable {
						Rows:Table.Rows,

						SHA256:Table.SHA256.clone(),
					},
				)
			})
			.collect(),

		Inputs:Manifest.Inputs.clone(),
	};

	crate::Shard::Publish::Fn(Store, crate::Shard::Enum::Enum::Upstream, || {
		Write(Store, &[Row])
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Tabular::Storage::Table;
