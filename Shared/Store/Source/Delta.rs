//! # Store::Delta: one edit step from one state version to the next
//!
//! ## What this is
//!
//! `Delta` rows: `{ State, VersionFrom, VersionTo, Changes, BeforeDigest,
//! AfterDigest, DirtyFrom, DirtyTo }` - one row per applied edit step on a
//! state, with the ordered `{ Range, RangeLength, Text }` changes and the
//! content digests before and after.
//!
//! Declared through `Family!` (`Keys: Summary`); rows are derived by the
//! document-state replay (SPIKE-DocumentState).
//!
//! ## What it refuses
//!
//! - A delta whose version does not advance or that names no state.

use serde::{Deserialize, Serialize};

/// One text change in a delta: the range replaced and the new text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
	pub StartLine:u32,

	pub StartColumn:u32,

	pub EndLine:u32,

	pub EndColumn:u32,

	pub RangeLength:u32,

	pub Text:String,
}

crate::Family! {

	Delta,

	Schema: "Land.Knowledge.Delta/dev",

	Table: Delta,

	Title: "Deltas",

	Projection: "deltas",

	Keys: Summary,

	Fields {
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
