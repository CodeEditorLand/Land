//! # Store::Service: the service identifiers VSCode declares, in the store
//!
//! ## What this is
//!
//! The `Service` table: one record per declared service site in the pinned
//! upstream source, written by the Element that reads that source and read by
//! anyone who needs the service surface. The store knows the record and the
//! table; the mechanism that declares services is the producer's knowledge and
//! is passed in with the write.
//!
//! ## Why it exists
//!
//! A fact written to a JSON file in `Target/` is one `rm` away from gone and a
//! second format to keep in step. The store is the one durable place facts
//! live; the file was only ever a transport. Facts belong in redb, JSON only
//! where the product itself speaks it (`product.json`,
//! `extensions.manifest.json`).
//!
//! ## What it refuses
//!
//! - A service without a module: a service whose owner cannot be named is not
//!   addressable.
//! - A partial write: the rows and the metadata record are replaced in one
//!   transaction, so the store never describes a fact it does not hold.
//! - A row that does not decode: reported, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Service/0";

/// How the container resolves a service: the derivation behind the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
	/// The mechanism that registers and resolves services (named by the
	/// producer).
	pub Mechanism:String,

	/// The module in the pinned source that defines the mechanism.
	pub Module:String,

	/// Which field the mechanism resolves by: `Id`, `Symbol`, or another name.
	pub Key:String,

	/// The syntactic form that was found, so the fact can be re-checked.
	pub Evidence:String,
}

/// One substitutable service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The decorator id the container resolves, e.g. `terminalService`.
	pub Id:String,

	/// The symbol that declares it, e.g. `ITerminalService`.
	pub Symbol:String,

	/// The tree-relative module that declares it.
	pub Module:String,

	/// The line of the declaration, as evidence; `None` when the producer did
	/// not record it (an unknown, never a fabricated line).
	pub Line:Option<u32>,

	/// The SHA-256 of the declaring file, as evidence; `None` when the
	/// producer did not record it.
	pub SourceSha256:Option<String>,

	/// Where it runs: `node`, `browser`, `both`, or `unknown`.
	pub Side:String,

	/// How many modules reference the symbol, which is the substitution cost.
	pub Dependents:usize,

	/// The derivation that decides the key: mechanism, module, field,
	/// evidence.
	pub Resolution:Resolution,

	/// What produced this record, so the record can be audited or replayed.
	pub Derivation:String,
}

impl Type {
	/// The value this record must be stored under, as the derivation defines
	/// it.
	pub fn Key(&self) -> &str {
		match self.Resolution.Key.as_str() {
			"Symbol" => &self.Symbol,

			_ => &self.Id,
		}
	}
}

/// Replace the service table with the records one derivation produced.
///
/// Rows and metadata are replaced in one transaction: a service that left the
/// derivation leaves the store, and a failed write leaves the previous table
/// whole. `Scanned` and `Skipped` are the coverage of the derivation, recorded
/// beside it.
pub fn Write(
	Store:&Path,

	Services:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => {
			redb::Database::create(Store)
				.map_err(|Each| format!("{}: {Each}", Store.display()))?
		},
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Service)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Services {
			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Services.len())
}

/// Every service record the store holds, sorted by key.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner =
		redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Service) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("service `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(B.Key()));

	Ok(Out)
}
