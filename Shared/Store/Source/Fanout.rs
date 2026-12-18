//! # Store::Fanout: the incremental fan-out of one committed write-set
//!
//! ## What this is
//!
//! `Plan(Store, Tables)` maps a set of changed tables to what must react: the
//! `View` rows that read those tables (`View::Reading`) and the `Hook` rows
//! attached to their writes (`Hook::Attached`, `After`). `Last_Written` reads
//! the most recent `Commitlog` row's write set (`Family:Count`) back into
//! table names, so a committed transaction's fan-out is derivable from the
//! log alone.
//!
//! ## Why it exists
//!
//! A write-set has to be fanned out to the read models and triggers that
//! depend on it. Land had the pieces (views declare `Reads`, hooks declare
//! `Table`, the commitlog records `Writes`) but no single function answering
//! "what reacts to this change"; `Plan` is that function and the seed for a
//! delta stream.
//!
//! ## What it refuses
//!
//! - Nothing at this level: an unknown table yields an empty fan-out. A
//!   `Commitlog` row without a write set yields no tables.

use std::path::Path;

/// What reacts to a write-set: the changed tables, the views reading them and
/// the hooks attached to them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
	pub Tables:Vec<String>,

	pub Views:Vec<String>,

	pub Hooks:Vec<String>,
}

/// Fan a write-set out to the views reading those tables and the hooks
/// attached to their writes (`After`).
pub fn Plan(Store:&Path, Tables:&[String]) -> Result<Type, String> {
	let mut Views:Vec<String> = Vec::new();

	let mut Hooks:Vec<String> = Vec::new();

	for Table in Tables {
		for Each in crate::View::Reading(Store, Table)? {
			if !Views.contains(&Each.Id) {
				Views.push(Each.Id);
			}
		}

		for Each in crate::Hook::Attached(Store, Table, "After")? {
			if !Hooks.contains(&Each.Id) {
				Hooks.push(Each.Id);
			}
		}
	}

	Views.sort();

	Hooks.sort();

	Ok(Type { Tables:Tables.to_vec(), Views, Hooks })
}

/// Fan the last committed transaction out: `Plan` over `Last_Written`.
pub fn Last(Store:&Path) -> Result<Type, String> {
	let Tables = Last_Written(Store)?;

	Plan(Store, &Tables)
}

/// One table's row changes inside a commitlog write set: the keys added and
/// the keys removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
	pub Table: String,

	pub Added: Vec<String>,

	pub Removed: Vec<String>,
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

		let Added:Vec<String> = Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})
			.unwrap_or_default();

		let Removed:Vec<String> = Parts
			.next()
			.map(|Text| {
				Text.split('\u{2}')
					.filter(|Each| !Each.is_empty())
					.map(|Each| Each.to_string())
					.collect()
			})
			.unwrap_or_default();

		Out.push(Change {
			Table,
			Added,
			Removed,
		});
	}

	Out
}

/// The table names of a commitlog write set (`Family:Count` entries).
pub fn Tables_Of(Writes:&[String]) -> Vec<String> {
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
	let Rows = crate::Commitlog::Read(Store)?;

	let Some(Last) = Rows.iter().max_by_key(|Each| Each.Seq) else {
		return Ok(Vec::new());
	};

	let mut Out:Vec<String> = Tables_Of(&Last.Writes);

	Ok(Out)
}
