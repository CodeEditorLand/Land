//! # Store::Claim: an Element's request for knowledge, read from the store
//!
//! ## What this is
//!
//! The `Claim` table: one subscription per (consumer, producer, kind) naming
//! what an Element needs before it can run. Written by whoever declares the
//! need; read by `Poll` and by a crate that expands its own Notice request at
//! compile time.
//!
//! ## Why it exists
//!
//! A request for knowledge is a fact like any other, and it lives in the store
//! with the rest of them - not in a JSON file beside the crate. The crate's
//! source names the store and its own identity; the request itself is generated
//! into the Claim table and read from there.
//!
//! ## What it refuses
//!
//! - An absent store: refused by name - "no store" and "no claims" are
//!   different answers.
//! - A row that does not decode: reported, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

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

	if let Ok(At) = Read.open_table(Table::Claim) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("claim `{}`: {Problem}", Key.value())
				})?;

			if One.Element == Element {
				Out.push(One);
			}
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
