//! # LibraryStore::Foundation::Family::Table_Digest

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists).
pub fn Fn(Store:&Path, Name:&str) -> Result<String, String> {

	let Families = All::Fn();

	let One =
		S!(Let_Some(Families.iter().find(|Each| Each.Name == Name), One, {
			return Err(format!("unknown family '{Name}'"));
		}));

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Table = Compositional::Recover! {
		Result: Read.open_table(One.Table),

		Miss: return Ok(String::new()),
	};

	let mut Rows:Vec<(String, Vec<u8>)> = Vec::new();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Rows.push((Key.value().to_string(), Value.value().to_vec()));
	}

	Ok(Digest_Rows::Fn(Rows))
}

use super::*;
