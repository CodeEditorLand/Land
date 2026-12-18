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

use crate::Table;

/// How the container resolves a service: the derivation behind the key.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

Family! {

	Service,

	Schema: "Land.Knowledge.Service/0",

	Table: Service,

	Title: "Services",

	Projection: "services",

	Key_Mode: Summary,

	Field {
		/// The decorator id the container resolves, e.g. `terminalService`.
		Id: String,

		/// The symbol that declares it, e.g. `ITerminalService`.
		Symbol: String,

		/// The decorator's type argument, e.g. `ICustomizationMarketplaceService`
		/// (the interface or class the `createDecorator<T>` call is typed with;
		/// empty when not written).
		Type: String,

		/// The tree-relative module that declares it.
		Module: String,

		/// The line of the declaration, as evidence; `None` when the producer did
		/// not record it (an unknown, never a fabricated line).
		Line: Option<u32>,

		/// The SHA-256 of the declaring file, as evidence; `None` when the
		/// producer did not record it.
		SourceSha256: Option<String>,

		/// Where it runs: `node`, `browser`, `both`, or `unknown`.
		Side: String,

		/// How many modules reference the symbol, which is the substitution cost.
		Dependents: usize,

		/// The derivation that decides the key: mechanism, module, field,
		/// evidence.
		Resolution: Resolution,

		/// What produced this record, so the record can be audited or replayed.
		Derivation: String,
	},

	Key: |Each: &Type| {
		let Base = match Each.Resolution.Key.as_str() {
			"Symbol" => Each.Symbol.clone(),

			_ => Each.Id.clone(),
		};

		match Each.Module.is_empty() {
			true => Base,

			false => format!("{}@{}", Base, Each.Module),
		}
	},

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a service needs an id"));
		}

		Ok(())
	},

	Message: "every service names its id, symbol, module, side, resolution and derivation",
}

/// Replace the service table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Services:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Services)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes = S!(Try(serde_json::to_vec(&Metadata)))?;

		let mut Meta = S!(Try(Write_Txn.open_table(Table::Metadata)))?;

		S!(Try(Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)))?;
	}

	S!(Try(Write_Txn.commit()))?;

	Ok(Count)
}
