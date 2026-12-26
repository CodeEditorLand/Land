//! # LibraryStore::Foundation::Family::Record_Commitlog

/// Append one `Commitlog` row for the transaction's write set before commit.
/// A transaction with no writes (read-only) appends nothing.
pub(super) fn Fn(Write:&redb::WriteTransaction) -> Result<(), String> {

	let Writes:Vec<String> =
		Pending_Writes.with(|Cell| Cell.borrow_mut().drain(..).collect());

	if Writes.is_empty() {
		return Ok(());
	}

	let Digest = Projective::File::Digest_Of::Fn(&Writes.join("\n"));

	let mut Table = S!(Try(Write.open_table(
		Tabular::Storage::Table::Foundation::Store::Commitlog::Const
	)))?;

	let mut Seq:u64 = 1;

	if let Some((Last, _)) = S!(Try(Table.last()))? {
		if let Ok(Prev) = Last.value().parse::<u64>() {
			Seq = Prev + 1;
		}
	}

	let Row = crate::Flow::Commitlog::Type {
		Digest,

		Outcome:Some(String::from("Ok")),

		Reducer:Some(crate::Flow::Reducer::Active::Fn()),

		Seq,

		Writes,
	};

	let Bytes = S!(Try(serde_json::to_vec(&Row)))?;

	S!(Try(Table.insert(Row.Key().as_str(), Bytes.as_slice())))?;

	let mut Hasher = sha2::Sha256::new();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Hasher.update(Key.value().as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Value.value());

		Hasher.update([b'\n']);
	}

	let Table_Digest = Projective::File::Hex::Fn(&Hasher.finalize());

	let mut Meta = S!(Try(Write.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const
	)))?;

	let Schema_Row = serde_json::json!({
		"Schema": crate::Flow::Commitlog::SCHEMA,
		"Scope": "global"
	});

	let Schema_Bytes = S!(Try(serde_json::to_vec(&Schema_Row)))?;

	S!(Try(Meta.insert(
		Tabular::Storage::Table::Metadata_For::Fn("commitlog").as_str(),

		Schema_Bytes.as_slice(),
	)))?;

	let Digest_Row = serde_json::json!({ "Digest": Table_Digest });

	let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

	let Digest_Key = format!("Metadata/commitlog/digest");

	S!(Try(Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())))?;

	// The commitlog is written straight into its table (it cannot call
	// `Write_Rows` from inside the commit path), so record its metadata and
	// canonical digest here, in the same transaction. The table iterates in
	// key order already, so the digest is computed in one streaming pass
	// instead of copying every row into memory.
	use sha2::Digest as _;

	Ok(())
}

use super::*;
