//! # LibraryStore::Flow::Rail::Write_Touches: append (upsert) touches to the journal

/// Append (upsert) touches to the journal.
///
/// Inside an active transaction (the cascade runs reducers in one) the touches
/// join that transaction instead of opening the store a second time.
pub fn Fn(Store: &Path, Row: &[Touch]) -> Result<usize, String> {
	let Encoded: Vec<(String, Vec<u8>)> = Row
		.iter()
		.map(|Each| {
			let Bytes = S!(Try(crate::Foundation::Family::Codec::Encode(
				&Each.Key(),
				Each
			)))?;

			Ok((Each.Key(), Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	crate::Foundation::Family::Write_Encoded::Fn(
		Store,
		Table::Structure::Flow::Touch::Const,
		&Encoded,
	)
}

use super::*;
