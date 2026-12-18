//! # Store::Stream: the per-commit delta feed over the commitlog
//!
//! ## What this is
//!
//! `Since(Store, After)` walks `Commitlog` rows with `Seq > After` and, for
//! each, fans its write set out through `Fanout::Plan`: one `Step` with the
//! sequence number, the tables written, the views reading them and the hooks
//! attached to them. `Cursor(Store)` returns the highest committed `Seq`
//! (0 when the log is empty), so a reader can resume from where it stopped.
//!
//! ## Why it exists
//!
//! `Fanout` answers "what reacts to this write-set"; a subscriber needs that
//! answer per committed transaction, in order, resumable. `Stream` is the
//! delta feed on top of the commitlog and the fan-out, and the seed for a
//! client-facing subscription stream.
//!
//! ## What it refuses
//!
//! - Nothing at this level: an empty log yields no steps and a cursor of 0.

use std::path::Path;

/// One committed transaction's fan-out: its sequence, tables, views, hooks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
	pub Seq:u64,

	pub Reducer:String,

	pub Tables:Vec<String>,

	pub Views:Vec<String>,

	pub Hooks:Vec<String>,
}

/// The steps committed after `After`, ordered by `Seq`.
pub fn Since(Store:&Path, After:u64) -> Result<Vec<Step>, String> {
	if !Store.exists() {
		return Ok(Vec::new());
	}

	let mut Out:Vec<Step> = Vec::new();

	for Row in crate::Commitlog::Read(Store)? {
		if Row.Seq <= After {
			continue;
		}

		let Tables = crate::Fanout::Tables_Of(&Row.Writes);

		let Plan = crate::Fanout::Plan(Store, &Tables)?;

		Out.push(Step {
			Seq:Row.Seq,
			Reducer:Row.Reducer.clone().unwrap_or_default(),
			Tables,
			Views:Plan.Views,
			Hooks:Plan.Hooks,
		});
	}

	Out.sort_by_key(|Each| Each.Seq);

	Ok(Out)
}

/// The highest committed sequence number, or 0 when the log is empty.
pub fn Cursor(Store:&Path) -> Result<u64, String> {
	if !Store.exists() {
		return Ok(0);
	}

	Ok(crate::Commitlog::Read(Store)?
		.iter()
		.map(|Each| Each.Seq)
		.max()
		.unwrap_or(0))
}
