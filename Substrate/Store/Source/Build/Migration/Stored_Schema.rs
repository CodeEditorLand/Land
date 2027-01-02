//! # LibraryStore::Build::Migration::Stored_Schema: the schema string recorded for one projection, when the store has one

/// The schema string recorded for one projection, when the store has one.
pub fn Fn(Store: &Path, Projection: &str) -> Result<Option<String>, String> {
	let Key = Tabular::Storage::Table::Metadata_For::Fn(Projection);

	let Bytes = S!(Let_Some(
		crate::Foundation::Family::Read_Metadata::Fn(Store, &Key)?,
		Bytes,
		{
			return Ok(None);
		}
	));

	let Value: serde_json::Value =
		S!(Try(crate::Foundation::Metadata::Decode(&Bytes)))?;

	Ok(Value
		.get("Schema")
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string()))
}

use super::*;
