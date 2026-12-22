//! # LibraryStore::Claim: an Element's request for knowledge, read from the store
//!
//! ## Contract
//!
//! - `Claim` rows MUST be one subscription per `(consumer, producer, kind)`
//!   naming what an Element needs before it can run.
//! - `Poll` and build readiness checks MUST read claims from the store, never
//!   from a JSON file beside the crate.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported, never skipped.
//!
//! ## Limits
//!
//! - Claims are facts in the store; the crate's source names only the store and
//!   its own identity.
//! - No alternate claim source.

use std::path::Path;

use redb::ReadableDatabase;

use serde::{Deserialize, Serialize};

use Tabular::Table;

/// The record schema this module reads.
pub const SCHEMA:&str = "Land.Knowledge.Claim/0";

/// One subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	pub Schema:String,

	/// The Element that needs it.
	pub Element:String,

	/// The Element that must produce it.
	pub From:String,

	/// What kind of artefact it needs: `Tree`, `Pages`, `File`, `Sidecar`.
	pub Kind:String,

	/// The variant it needs it for, or empty when any variant will do.
	pub Variant:String,
}

impl Type {

	/// The store key: one claim per consumer, producer and kind.
	pub fn Key(&self) -> String {
		format!("{}/{}/{}", self.Element, self.From, self.Kind)
	}
}

/// Every claim one Element holds, sorted by key.
pub fn Read(Store:&Path, Element:&str) -> Result<Vec<Type>, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = Tabular::Row::Bytes(&Read, Table::Claim)?;

	let mut Out:Vec<Type> = Tabular::Row::Parse(Row, |Key, Bytes| {
		S!(Spanned(serde_json::from_slice(Bytes), "claim `{}`: {}", Key))
	})?;

	// The parse cannot filter: the element is a field of the record, so the
	// rows of another element are dropped after they are read.
	Out.retain(|Each| Each.Element == Element);

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
