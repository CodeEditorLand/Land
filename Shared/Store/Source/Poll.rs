//! # Store::Poll: answer one Element's question against the store
//!
//! ## What this is
//!
//! The behaviour behind every generated `Notice::Poll`: read the artefacts table,
//! compare it with the needs the Element declared, and report readiness.
//!
//! ## Why it exists
//!
//! The macro generates *data* - a name and a list of needs - and this function does
//! the work. Putting the reading inside the macro would inline `redb` at every
//! expansion site, so each Element would need its own `redb` dependency and its own
//! copy of the query. One function, one answer.
//!
//! ## What it refuses
//!
//! - An absent store: refused by name, because "no store" and "no artefacts" lead to
//!   opposite conclusions about whether an Element may proceed.
//! - A row that does not decode: reported, never skipped - a skipped artefact makes a
//!   consumer believe it has everything.

use std::path::Path;

// `begin_read` and `open_table` are trait methods, not inherent ones: without these
// two imports the calls compile nowhere, which is how this crate failed the first time.
use redb::{ReadableDatabase, ReadableTable};

use crate::Table;

/// What the store says about one Element's needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {
	/// True when every need is satisfied.
	pub Ready:bool,

	/// The unsatisfied needs, as `producer/kind`.
	pub Waiting:Vec<String>,

	/// How many artefacts the store holds in total.
	pub Published:usize,
}

/// Poll the store for one Element's needs.
pub fn Fn(Store:&Path, Needs:&[(&str, &str)]) -> Result<Readiness, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = redb::Database::open(Store).map_err(|Each| format!("{}: {Each}", Store.display()))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Artefacts:Vec<(String, String)> = Vec::new();

	// An absent table and an empty table are the same answer: nothing has been
	// published. Only an absent *store* is a different answer, and that is refused
	// above.
	if let Ok(At) = Read.open_table(Table::Artefact) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (_Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let Text = std::str::from_utf8(Bytes.value())
				.map_err(|Problem| format!("{Problem}"))?
				.to_string();

			let Value:serde_json::Value =
				serde_json::from_str(&Text).map_err(|Problem| format!("{Problem}"))?;

			let From = Value
				.get("Element")
				.and_then(|One| One.as_str())
				.unwrap_or_default()
				.to_string();

			let Kind = Value
				.get("Kind")
				.and_then(|One| One.as_str())
				.unwrap_or_default()
				.to_string();

			Artefacts.push((From, Kind));
		}
	}

	let Published = Artefacts.len();

	let mut Waiting:Vec<String> = Vec::new();

	for (From, Kind) in Needs {
		let Found = Artefacts
			.iter()
			.any(|(One, Other)| One == From && Other == Kind);

		if !Found {
			Waiting.push(format!("{From}/{Kind}"));
		}
	}

	Ok(Readiness {
		Ready:Waiting.is_empty(),

		Waiting,

		Published,
	})
}
