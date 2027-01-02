//! # LibraryStore::Foundation::Family::Write_Rows: replace a table's rows with the validated, canonical typed-binary (`LTF1`) rows

/// Replace a table's rows with the validated, canonical typed-binary (`LTF1`)
/// rows. A replacing write whose incoming canonical digest already equals the
/// stored projection digest and whose projection metadata exists skips the row
/// table entirely. Otherwise rows whose stored bytes already equal the encoded
/// bytes are left untouched, keys the write no longer owns are removed, and
/// only changed rows are inserted. The key order and canonical digest plan are
/// computed before the transaction opens, so sorting and hashing never hold the
/// write lock. When `Projection` names `(projection, schema)`, the same
/// transaction writes the `Metadata/<projection>` row `{ Schema, Scope:
/// "global" }` and its canonical digest when the table content changed. Returns
/// the number of rows inserted or replaced (the changed rows), not the size of
/// the incoming row set.
pub fn Fn<T: Serialize>(
	Store: &Path,

	Name: &str,

	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Rows: &[T],

	Key: impl Fn(&T) -> String,

	Validate: impl Fn(&Path, &T) -> Result<(), String>,

	Projection: Option<(&'static str, &'static str)>,

	Append: bool,

	Scope: Option<fn(&T) -> String>,

	Event: bool,
) -> Result<usize, String> {
	// Validate before opening the write transaction: a cross-table validation
	// reads other tables, and redb refuses a second handle on the same file
	// while one is open.
	for Each in Rows {
		Validate(Store, Each)?;
	}

	// Two rows with the same key would silently overwrite one another: refused
	// before the write transaction opens. Keys are computed once and reused for
	// the duplicate check, the commitlog write set and the encoded rows.
	let mut Seen: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	let mut Keys: Vec<String> = Vec::with_capacity(Rows.len());

	for Each in Rows {
		let At = Key(Each);

		S!(Guard(
			Seen.insert(At.clone()),
			format!(
				"duplicate key `{At}`: a family table holds one row per key"
			)
		));

		Keys.push(At);
	}

	let Count = Rows.len();

	let Added = Keys.join("\u{2}");

	// Encode every row as canonical typed binary (`LTF1`) before the
	// transaction opens: encoding a large table is a real share of a write, and
	// doing it inside the transaction would hold the single-writer lock for
	// that whole time.
	let Encoded: Vec<(String, Vec<u8>)> = Rows
		.iter()
		.zip(Keys)
		.map(|(Each, Key)| {
			let Bytes =
				S!(Try(crate::Foundation::Family::Codec::Encode(&Key, Each)))?;

			Ok((Key, Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	// `Scope` names a field whose value is the key's first segment: only rows
	// owned by the incoming rows' scopes are replaced, the other scopes in the
	// same table survive.
	let Owners: Option<bbtree::unsync::BBTreeSet<String>> =
		Scope.map(|Scope| Rows.iter().map(|Each| Scope(Each)).collect());

	// A replacing write plans its key order and canonical digest before the
	// transaction opens, so sorting and hashing never hold the single-writer
	// lock; the same plan drives the changed-key pass inside the transaction.
	let Plan = if Projection.is_some() && !Append && Owners.is_none() {
		Some(Row_Diff::Plan::New(&Encoded))
	} else {
		None
	};

	let Written = crate::Foundation::Family::Txn::Fn(Store, || {
		let (Removed_Raw, Written) = Write_Active::Fn(
			At,
			&Encoded,
			&Owners,
			Projection,
			Append,
			Plan.as_ref(),
		)?;

		// A key removed and re-inserted in the same write is an update, not a
		// delete: the net removed set excludes the keys the write adds.
		let Removed: Vec<String> =
			Removed_Raw.into_iter().filter(|One| !Seen.contains(One)).collect();

		// The write set entry is `Name:Count` plus the added and removed keys
		// separated by unit/record separators, so a reader can diff rows per
		// commit (`Fanout::Changes_Of`). `Count` and `Added` keep the logical
		// replacement set a full replace always recorded; only the physical
		// row writes are skipped for unchanged rows.
		Pending_Writes.with(|Cell| {
			Cell.borrow_mut().push(format!(
				"{Name}:{Count}\u{1}{Added}\u{1}{}",
				Removed.join("\u{2}")
			));
		});

		if Event {
			Pending_Events.with(|Cell| Cell.borrow_mut().push(At));
		}

		// The reducers attached to this family (`After` / `Write`) run in the
		// same transaction; a hook failure aborts the write with it.
		crate::Flow::Hook::Dispatch::Fn(Store, Name, "After")?;

		Ok(Written)
	})?;

	Ok(Written)
}

use super::*;
