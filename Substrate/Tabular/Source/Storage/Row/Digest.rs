//! # Tabular::Storage::Row::Digest: Digest

/// Digest a slice of rows in canonical `(key, JSON bytes)` form.
///
/// The keys are sorted first and each row is serialized into one reused buffer
/// in key order, so the canonical digest streams without retaining every
/// encoded row in memory.
pub fn Fn<T:serde::Serialize>(
	Rows:&[T],

	Key:impl Fn(&T) -> String,
) -> Result<String, String> {
	let Keys:Vec<String> = Rows.iter().map(&Key).collect();

	let mut Order:Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Keys[*Left].cmp(&Keys[*Right]));

	let mut Builder = Hosted::Digest::Rows::Builder::New();

	let mut Bytes:Vec<u8> = Vec::new();

	for Index in Order {
		Bytes.clear();

		serde_json::to_writer(&mut Bytes, &Rows[Index])
			.map_err(|Error| Error.to_string())?;

		Builder.Row(&Keys[Index], &Bytes);
	}

	Ok(Builder.Finish())
}

use rayon::prelude::*;
use redb::{ReadTransaction, ReadableTable, TableDefinition};

use crate::Storage::Row::Bytes::Fn as Bytes;
