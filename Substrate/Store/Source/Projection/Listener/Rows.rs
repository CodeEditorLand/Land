//! # LibraryStore::Projection::Listener::Rows: the rows a listener's query matches: the watched table's rows as JSON, filtered by `Where` (`Filter::Allows`) when non-empty

/// The rows a listener's query matches: the watched table's rows as JSON,
/// filtered by `Where` (`Filter::Allows`) when non-empty. A listener whose
/// table is not a family is refused by name.
pub fn Fn(
	Store: &std::path::Path,

	ID: &str,
) -> Result<Vec<serde_json::Value>, String> {
	let One = Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("unknown listener `{ID}`"))?;

	let Family = crate::Foundation::Family::All::Fn()
		.into_iter()
		.find(|Each| Each.Name() == One.Table)
		.ok_or_else(|| {
			format!(
				"listener `{ID}` watches `{}`, which no family owns",
				One.Table
			)
		})?;

	let Rows = (Family.Hooks.Rows)(Store)?;

	let mut Out: Vec<serde_json::Value> = Vec::new();

	for Row in Rows {
		if !One.Where.is_empty()
			&& !crate::Projection::Filter::Allows::Fn(&One.Where, &Row)
		{
			continue;
		}

		// Row-level security: a filter on the watched table hides rows the
		// query would otherwise return.
		if !crate::Projection::Filter::Permits::Fn(Store, &One.Table, &Row)? {
			continue;
		}

		Out.push(Row);
	}

	Ok(Out)
}

use super::*;
