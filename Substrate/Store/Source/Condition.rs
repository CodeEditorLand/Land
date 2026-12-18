//! # Store::Condition: the host conditions the source asks about, in the store
//!
//! ## Contract
//!
//! - `Condition` rows MUST record one platform/host condition site
//!   (`isWindows`, `isMacintosh`, `isLinux`, `isWeb`, `isNative`,
//!   `process.platform`) with module, line, file digest and side.
//! - A condition without kind or module MUST be refused at derivation; a row
//!   that does not decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Sites are evidence for reachability and pruning; an unresolved dynamic
//!   condition is a refusal, never a guess.
//! - Derived from source; no hand-written condition list.

use std::path::Path;

use crate::Table;

Family! {

	Condition,

	Schema: "Land.Knowledge.Condition/dev",

	Table: Condition,

	Title: "Conditions",

	Projection: "conditions",

	Key_Mode: Summary,

	Field {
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
