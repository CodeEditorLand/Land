//! # LibraryStore::Lifecycle::Delta: one edit step from one state version to the next
//!
//! ## Contract
//!
//! - `Delta` rows `{ State, VersionFrom, VersionTo, Changes, BeforeDigest,
//!   AfterDigest, DirtyFrom, DirtyTo }` MUST record one applied edit step with
//!   ordered changes and content digests.
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`) and derived
//!   by document-state replay; a delta without a state or with a non-advancing
//!   version MUST be refused.
//!
//! ## Limits
//!
//! - Derived rows only; replay owns writes.
//! - No hand-written delta journal.

/// One text change in a delta: the range replaced and the new text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
	pub StartLine: u32,

	pub StartColumn: u32,

	pub EndLine: u32,

	pub EndColumn: u32,

	pub RangeLength: u32,

	pub Text: String,
}

Family! {

	Delta,

	Schema: "Land.Knowledge.Delta/dev",

	Table: Tabular::Storage::Table::Model::State::Delta::Const,

	Title: "Deltas",

	Projection: "deltas",

	Key_Mode: Summary,

	Field {
		State: String,

		VersionFrom: i64,

		VersionTo: i64,

		Changes: Vec<Change>,

		BeforeDigest: String,

		AfterDigest: String,

		DirtyFrom: bool,

		DirtyTo: bool,
	},

	Key: |Each: &Type| format!("{}@{}->{}", Each.State, Each.VersionFrom, Each.VersionTo),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.State.is_empty() || Each.VersionTo <= Each.VersionFrom {
			return Err(String::from(
				"a delta needs a state and a version that advances",
			));
		}

		Ok(())
	},

	Message: "every delta names a state and advances its version",
}

use serde::{Deserialize, Serialize};
