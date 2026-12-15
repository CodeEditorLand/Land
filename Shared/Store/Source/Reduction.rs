//! # Store::Reduction: the reducer event journal
//!
//! ## What this is
//!
//! `Reduction` rows: `{ Reducer, Seq, Output_Digest, Touches }` - one row per
//! reducer run whose output digest changed. An idempotent re-run (same digest)
//! appends nothing.
//!
//! ## Why it exists
//!
//! Subscribing to the *act* of reducing (not only to rail state) needs an
//! event. The reduction row is that event: reducers append it, subscribers
//! (checks, projections, further reducers) watch `Reduction/<Reducer>`.
//!
//! ## What it refuses
//!
//! - A reduction without a reducer id: refused at write.
//! - A duplicate digest for the same reducer: skipped, not appended.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Reduction/dev";

/// One reduction event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Reducer:String,

	pub Seq:u64,

	pub Output_Digest:String,

	pub Touches:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String { format!("{}#{}", self.Reducer, self.Seq) }
}

/// Append a reduction if its output digest changed; returns the new sequence
/// number.
pub fn Append(
	Store:&Path,

	Reducer:&str,

	Output_Digest:&str,

	Touches:&[String],
) -> Result<Option<u64>, String> {
	if Reducer.is_empty() {
		return Err(String::from("a reduction needs a reducer id"));
	}

	let Existing = Read(Store).unwrap_or_default();

	let Last = Existing
		.iter()
		.filter(|Each| Each.Reducer == Reducer)
		.max_by_key(|Each| Each.Seq);

	if let Some(Before) = Last {
		if Before.Output_Digest == Output_Digest {
			return Ok(None);
		}
	}

	let Seq = Last.map(|Each| Each.Seq + 1).unwrap_or(1);

	let One = Type {
		Reducer:Reducer.to_string(),

		Seq,

		Output_Digest:Output_Digest.to_string(),

		Touches:Touches.to_vec(),
	};

	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Reduction)
			.map_err(|Each| format!("{Each}"))?;

		let Bytes =
			serde_json::to_vec(&One).map_err(|Each| format!("{Each}"))?;

		At.insert(One.Key().as_str(), Bytes.as_slice())
			.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Some(Seq))
}

/// Every reduction the store holds, sorted by reducer then sequence.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Reduction) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("reduction `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| {
		(A.Reducer.clone(), A.Seq).cmp(&(B.Reducer.clone(), B.Seq))
	});

	Ok(Out)
}
