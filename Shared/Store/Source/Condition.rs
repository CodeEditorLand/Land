//! # Store::Condition: the host conditions the source asks about, in the store
//!
//! ## What this is
//!
//! The `Condition` table: one record per platform/host condition site in the
//! pinned upstream source - `isWindows`, `isMacintosh`, `isLinux`, `isWeb`,
//! `isNative` and `process.platform` - with its module, line, file digest and
//! side.
//!
//! ## Why it exists
//!
//! A variant build (`Product=Headless`, `Host=macOS`, ...) may only keep what
//! its host can reach; the condition sites are the evidence for what is
//! reachable and what is pruned, and an unresolved dynamic condition becomes a
//! refusal, never a guess.
//!
//! ## What it refuses
//!
//! - A condition without a kind or module: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Condition,
	Schema: "Land.Knowledge.Condition/dev",
	Table: Condition,
	Title: "Conditions",
	Projection: "conditions",
	Keys: Summary,
	Fields {
		/// `isWindows` | `isMacintosh` | `isLinux` | `isWeb` | `isNative` |
		/// `process.platform`.
		Kind: String,
		/// The condition expression as written.
		Expression: String,
		Module: String,
		Line: Option<u32>,
		SourceSha256: Option<String>,
		Side: String,
		Derivation: String,
	},
	Key: |Each: &Type| format!("{}:{}:{}", Each.Module, Each.Line.unwrap_or(0), Each.Kind),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Kind.is_empty() {
			return Err(String::from("a condition needs a kind"));
		}

		Ok(())
	},
	Message: "every condition names its kind, expression, module, side and derivation",
}

/// Replace the condition table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Conditions:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Conditions)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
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

		let mut Meta = Write_Txn
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write_Txn.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Count)
}
