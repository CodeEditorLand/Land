//! # LibraryStore::Foundation::Family::Row_Diff: one key-sorted plan for digest and changed keys
//!
//! ## Contract
//!
//! - `Plan::New(<Encoded>)`: sorts the encoded rows' indices by key once and
//!   computes the canonical row digest over that order (key, NUL, encoded
//!   bytes, newline per row) through `Hosted::Digest::Rows::Builder`. The plan
//!   borrows no encoded bytes and copies none: it owns only the key order and
//!   the digest string.
//! - `Plan::Apply` / `Apply`: one shared changed-key pass used by
//!   `Family::Write_Active` and `Derived::Publish`: rows whose stored bytes
//!   differ are inserted, rows whose stored bytes already equal the incoming
//!   bytes are left untouched, and keys the write no longer owns are removed
//!   (all keys for a replacing write, only owned scopes for a scoped write).
//!   Membership uses binary search over the key-sorted order, so no second key
//!   set or encoded-row copy is materialized.
//! - `MUST` preserve the exact canonical digest material and the historical
//!   key-removal order (redb key order) so digests, commitlog write sets and
//!   metadata bytes stay identical to the previous per-owner implementations.
//!
//! ## Limits
//!
//! - Operates on one open redb write table inside an active transaction;
//!   callers own transaction, projection metadata and provenance writes.
//! - An empty encoded set removes every owned key and has the empty-stream
//!   canonical digest.

/// The key order and canonical digest of one encoded row set.
pub struct Plan {
	Order: Vec<usize>,

	Digest: String,
}

/// What one changed-key pass inserted or removed.
pub struct Outcome {
	/// Keys removed because the write no longer owns them, in table key order.
	pub Removed: Vec<String>,

	/// Rows inserted or replaced because their stored bytes differed.
	pub Written: usize,
}

impl Plan {
	/// Sort the encoded rows by key once and stream the canonical digest.
	pub fn New(Encoded: &[(String, Vec<u8>)]) -> Self {
		let Order = Order_Keys(Encoded);

		let mut Builder = Hosted::Digest::Rows::Builder::New();

		for Index in &Order {
			let (Key, Bytes) = &Encoded[*Index];

			Builder.Row(Key, Bytes);
		}

		Plan { Order, Digest: Builder.Finish() }
	}

	/// The canonical digest of the encoded rows.
	pub fn Digest(&self) -> &str { &self.Digest }

	/// The key-sorted row indices.
	pub fn Order(&self) -> &[usize] { &self.Order }

	/// Apply the encoded rows to an open table in this plan's key order.
	pub fn Apply<'a>(
		&self,

		Table: &mut redb::Table<'a, &'static str, &'static [u8]>,

		Encoded: &[(String, Vec<u8>)],

		Append: bool,

		Owners: Option<&bbtree::unsync::BBTreeSet<String>>,
	) -> Result<Outcome, String> {
		Apply(Table, Encoded, Some(&self.Order), Append, Owners)
	}
}

/// Apply encoded rows to one open table, inserting only changed rows and
/// removing stale keys.
pub fn Apply<'a>(
	Table: &mut redb::Table<'a, &'static str, &'static [u8]>,

	Encoded: &[(String, Vec<u8>)],

	Order: Option<&[usize]>,

	Append: bool,

	Owners: Option<&bbtree::unsync::BBTreeSet<String>>,
) -> Result<Outcome, String> {
	let Existing_Count = Table
		.len()
		.map_err(|Problem| format!("count table rows: {Problem}"))?;

	let mut Written = 0usize;

	let mut Missing = 0usize;

	match Order {
		Some(Order) => {
			for Index in Order {
				let (Key, Bytes) = &Encoded[*Index];

				Apply_Row(Table, Key, Bytes, &mut Written, &mut Missing)?;
			}
		},

		None => {
			for (Key, Bytes) in Encoded {
				Apply_Row(Table, Key, Bytes, &mut Written, &mut Missing)?;
			}
		},
	}

	let mut Removed: Vec<String> = Vec::new();

	if !Append {
		// A key-sorted index is the only membership structure needed: a digest
		// plan already owns one, otherwise build the index alone (no
		// encoded-row copy). The replacement removes keys in redb key order.
		let Owned_Order =
			if Order.is_none() { Some(Order_Keys(Encoded)) } else { None };

		let Sorted_Order: &[usize] =
			Order.or(Owned_Order.as_deref()).unwrap_or(&[]);

		match Owners {
			Some(Owners) => {
				Table
					.retain(|One, _| {
						let First = One.split('/').next().unwrap_or("");

						if Owners.contains(First)
							&& !Contains(Encoded, Sorted_Order, One)
						{
							Removed.push(One.to_string());

							false
						} else {
							true
						}
					})
					.map_err(|Problem| {
						format!("remove stale rows: {Problem}")
					})?;
			},

			// Every incoming key already existed and the counts agree, so the
			// key sets are equal and no stale key can exist; skip the table
			// scan.
			None if Missing == 0
				&& Existing_Count as usize == Encoded.len() => {},

			None => {
				Table
					.retain(|One, _| {
						if !Contains(Encoded, Sorted_Order, One) {
							Removed.push(One.to_string());

							false
						} else {
							true
						}
					})
					.map_err(|Problem| {
						format!("remove stale rows: {Problem}")
					})?;
			},
		}
	}

	Ok(Outcome { Removed, Written })
}

fn Apply_Row<'a>(
	Table: &mut redb::Table<'a, &'static str, &'static [u8]>,

	Key: &str,

	Bytes: &[u8],

	Written: &mut usize,

	Missing: &mut usize,
) -> Result<(), String> {
	let (Unchanged, Found) = match Table
		.get(Key)
		.map_err(|Problem| format!("read row `{Key}`: {Problem}"))?
	{
		Some(Existing) => (Existing.value() == Bytes, true),

		None => (false, false),
	};

	if Unchanged {
		return Ok(());
	}

	Table
		.insert(Key, Bytes)
		.map_err(|Problem| format!("write row `{Key}`: {Problem}"))?;

	*Written += 1;

	if !Found {
		*Missing += 1;
	}

	Ok(())
}

fn Order_Keys(Encoded: &[(String, Vec<u8>)]) -> Vec<usize> {
	let mut Order: Vec<usize> = (0..Encoded.len()).collect();

	Order.sort_by(|Left, Right| Encoded[*Left].0.cmp(&Encoded[*Right].0));

	Order
}

fn Contains(Encoded: &[(String, Vec<u8>)], Order: &[usize], Key: &str) -> bool {
	Order.binary_search_by(|Index| Encoded[*Index].0.as_str().cmp(Key)).is_ok()
}

use redb::{ReadableTable, ReadableTableMetadata};
