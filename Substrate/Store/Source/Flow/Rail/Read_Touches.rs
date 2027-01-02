//! # LibraryStore::Flow::Rail::Read_Touches: every touch the store holds, sorted by rail then sequence

/// Every touch the store holds, sorted by rail then sequence.
pub fn Fn(Store: &Path) -> Result<Vec<Touch>, String> {
	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let mut Out: Vec<Touch> = Tabular::Storage::Row::Parse::Fn(
		Tabular::Storage::Row::Bytes::Fn(
			&Read,
			Table::Structure::Flow::Touch::Const,
		)?,
		|Key, Bytes| {
			S!(Spanned(
				crate::Foundation::Family::Codec::Decode(Bytes),
				"touch `{}`: {}",
				Key
			))
		},
	)?;

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Rail.clone(), Each.Seq)
	});

	Ok(Out)
}

use super::*;
