//! # Hosted::Persistence::Change: typed persistence change notifications

/// One key-level change committed to a persisted record.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
	/// `Key` was inserted or its value changed from `Old` to `New`.
	Set {
		/// Entry key.
		Key: String,

		/// Value before the write, or `None` when the key was absent.
		Old: Option<Value>,

		/// Value after the write.
		New: Value,
	},

	/// `Key` was removed; `Old` is the value it held before removal.
	Clear {
		/// Entry key.
		Key: String,

		/// Value before removal.
		Old: Value,
	},
}

/// One typed change notification emitted after a successful atomic write.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
	/// Persisted file whose record changed.
	pub Path: PathBuf,

	/// Domain schema identifier of the record.
	pub Schema: String,

	/// Schema version of the written record.
	pub Version: u32,

	/// Key-level change.
	pub Kind: Kind,
}

use std::path::PathBuf;

use serde_json::Value;
