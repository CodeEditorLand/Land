//! # LibraryStore::Flow::Stream: the per-commit delta feed over the commitlog
//!
//! ## Contract
//!
//! - `Since(Store, After)` MUST walk `Commitlog` rows with `Seq > After` and
//!   fan each write set through `Fanout::Plan` into one `Step`.
//! - `Cursor(Store)` MUST return the highest committed `Seq` (0 when empty) so
//!   a reader can resume.
//! - An empty log MUST yield no steps and a cursor of 0.
//!
//! ## Limits
//!
//! - `Stream` is the ordered, resumable feed on top of commitlog and fan-out.
//! - No second commit feed.

/// One committed transaction's fan-out: its sequence, tables, views, hooks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
	pub Seq: u64,

	pub Reducer: String,

	pub Table: Vec<String>,

	pub Views: Vec<String>,

	pub Hooks: Vec<String>,
}

#[path = "Stream/Since.rs"]
pub mod Since;

#[path = "Stream/Cursor.rs"]
pub mod Cursor;

use std::path::Path;
