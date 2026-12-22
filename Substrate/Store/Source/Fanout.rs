//! # LibraryStore::Fanout: the incremental fan-out of one committed write-set
//!
//! ## Contract
//!
//! - `Plan(Store, Table)` MUST map changed tables to the `View` rows reading
//!   them and `Hook` rows attached (`After`); `Last_Written` MUST read the
//!   latest `Commitlog` write set back into table names.
//! - An unknown table MUST yield an empty fan-out; a `Commitlog` row without a
//!   write set MUST yield no tables.
//!
//! ## Limits
//!
//! - `Plan` is the single function answering what reacts to a change; the seed
//!   for a delta stream.
//! - No second fan-out rule.

use std::path::Path;

/// What reacts to a write-set: the changed tables, the views reading them and
/// the hooks attached to them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {

	pub Table:Vec<String>,

	pub Views:Vec<String>,

	pub Hooks:Vec<String>,
}

/// Fan a write-set out to the views reading those tables and the hooks
/// attached to their writes (`After`).
pub fn Plan(Store:&Path, Table:&[String]) -> Result<Type, String> {

	let mut Views:Vec<String> = Vec::new();

	let mut Hooks:Vec<String> = Vec::new();

	for One in Table {
		for Each in crate::View::Reading(Store, One)? {
			if !Views.contains(&Each.ID) {
				Views.push(Each.ID);
			}
		}

		for Each in crate::Hook::Attached(Store, One, "After")? {
			if !Hooks.contains(&Each.ID) {
				Hooks.push(Each.ID);
			}
		}
	}

	Views.sort();

	Hooks.sort();

	Ok(Type { Hooks, Table:Table.to_vec(), Views })
}

/// Fan the last committed transaction out: `Plan` over `Last_Written`.
pub fn Last(Store:&Path) -> Result<Type, String> {

	let Table = Last_Written(Store)?;

	Plan(Store, &Table)
}

/// One table's row changes inside a commitlog write set: the keys added and
/// the keys removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {

	pub Table:String,

	pub Added:Vec<String>,

	pub Removed:Vec<String>,
}

/// Parse commitlog write-set entries (`Name:Count\u{1}added\u{1}removed`) into
/// per-table row changes. An entry with only `Name:Count` (older rows) has no
/// keys: it yields a change with empty lists.
pub fn Changes_Of(Writes:&[String]) -> Vec<Change> {

	let mut Out:Vec<Change> = Vec::new();

	for Entry in Writes {
		let Table = Entry.split(':').next().unwrap_or("").to_string();

		if Table.is_empty() {
			continue;
		}

		let mut Parts = Entry.split('\u{1}');

		let _ = Parts.next();

		let Added:Vec<String> = S!(Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})
			|> Default);

		let Removed:Vec<String> = S!(Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})
			|> Default);

		Out.push(Change { Added, Removed, Table });
	}

	Out
}

/// The table names of a commitlog write set (`Family:Count` entries).
pub fn Table_Of(Writes:&[String]) -> Vec<String> {

	let mut Out:Vec<String> = Writes
		.iter()
		.filter_map(|Each| Each.split(':').next().map(|Name| Name.to_string()))
		.filter(|Each| !Each.is_empty())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// The tables written by the last committed transaction, read back from the
/// `Commitlog` row with the highest `Seq`.
pub fn Last_Written(Store:&Path) -> Result<Vec<String>, String> {

	let Row = crate::Commitlog::Read(Store)?;

	let Last = S!(Let_Some(Row.iter().max_by_key(|Each| Each.Seq), Last, {
		return Ok(Vec::new());
	}));

	let Out:Vec<String> = Table_Of(&Last.Writes);

	Ok(Out)
}
