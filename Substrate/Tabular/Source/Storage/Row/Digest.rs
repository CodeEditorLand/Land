//! # Tabular::Storage::Row::Digest: Digest

use rayon::prelude::*;
use redb::{ReadTransaction, ReadableTable, TableDefinition};

use crate::Storage::Row::Bytes::Fn as Bytes;

/// Digest a slice of rows in canonical `(key, JSON bytes)` form.
pub fn Fn<T:serde::Serialize>(
	Rows:&[T],

	Key:impl Fn(&T) -> String,
) -> Result<String, String> {
	Ok(::Kernel::Identity::DigestRows::Fn({
		let Eliminated:Vec<(String, Vec<u8>)> = Rows
			.iter()
			.map(|Each| {
				let Bytes = serde_json::to_vec(Each)
					.map_err(|Error| Error.to_string())?;

				Ok((Key(Each), Bytes))
			})
			.collect::<Result<Vec<_>, String>>()?;

		Eliminated
	}))
}
