//! # LibraryStore::Contract::Condition: the host conditions the source asks about, in the store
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

Family! {

	Condition,

	Schema: "Land.Knowledge.Condition/dev",

	Table: Tabular::Storage::Table::Contract::Command::Condition::Const,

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

		SourceSHA256: Option<String>,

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
	Store: &Path,

	Conditions: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Conditions, SCHEMA, Scanned, Skipped, Derivation, Projection,
		Write,
	)
}

use std::path::Path;

use Tabular::Storage::Table;
