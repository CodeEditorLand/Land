//! # LibraryStore::Stream: the per-commit delta feed over the commitlog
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

use std::path::Path;

/// One committed transaction's fan-out: its sequence, tables, views, hooks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {

	pub Seq:u64,

	pub Reducer:String,

	pub Table:Vec<String>,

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

		let Table = crate::Fanout::Table_Of(&Row.Writes);

		let Plan = crate::Fanout::Plan(Store, &Table)?;

		Out.push(Step {
			Hooks:Plan.Hooks,
			Reducer:S!(Row.Reducer.clone() |> Default),
			Seq:Row.Seq,
			Table,
			Views:Plan.Views,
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
