//! # LibraryStore::Flow::Rail::Read_Touches

use super::*;

/// Every touch the store holds, sorted by rail then sequence.
pub fn Fn(Store:&Path) -> Result<Vec<Touch>, String> {
	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = Tabular::Storage::Row::Bytes::Fn(&Read, Table::Structure::Flow::Touch::Const)?;

	let mut Out:Vec<Touch> = Tabular::Storage::Row::Parse::Fn(Row, |Key, Bytes| {
		S!(Spanned(serde_json::from_slice(Bytes), "touch `{}`: {}", Key))
	})?;

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| (Each.Rail.clone(), Each.Seq));

	Ok(Out)
}
