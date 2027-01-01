//! # Tabular::Storage::Row::Digest: Digest
//!
//! ## Contract
//! - `Fn(<Rows>, <Key>)` is the legacy external-row digest over JSON bytes;
//!   `Typed(<Rows>, <Key>)` MUST hash canonical typed binary rows
//!   (`Record::Codec` `LTF1` bytes) in sorted key order with no JSON text.
//! - Keys are sorted first and each row streams into one reused buffer.

/// Digest canonical typed binary rows in sorted `(key, LTF1 bytes)` order.
pub fn Typed(
	Rows: &[crate::Record::Codec::Row],

	Key: impl Fn(&crate::Record::Codec::Row) -> String,
) -> Result<String, String> {
	let Keys: Vec<String> = Rows.iter().map(&Key).collect();

	let mut Order: Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Keys[*Left].cmp(&Keys[*Right]));

	let mut Builder = Hosted::Digest::Rows::Builder::New();

	for Index in Order {
		let Bytes = crate::Record::Codec::Encode(&Rows[Index])?;

		Builder.Row(&Keys[Index], &Bytes);
	}

	Ok(Builder.Finish())
}

/// Digest a slice of rows in canonical `(key, JSON bytes)` form (external
/// boundary rows).
///
/// The keys are sorted first and each row is serialized into one reused buffer
/// in key order, so the canonical digest streams without retaining every
/// encoded row in memory.
pub fn Fn<T: serde::Serialize>(
	Rows: &[T],

	Key: impl Fn(&T) -> String,
) -> Result<String, String> {
	let Keys: Vec<String> = Rows.iter().map(&Key).collect();

	let mut Order: Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Keys[*Left].cmp(&Keys[*Right]));

	let mut Builder = Hosted::Digest::Rows::Builder::New();

	let mut Bytes: Vec<u8> = Vec::new();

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
