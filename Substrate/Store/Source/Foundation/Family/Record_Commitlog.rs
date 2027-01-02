//! # LibraryStore::Foundation::Family::Record_Commitlog: append one `Commitlog` row for the transaction's write set before commit

/// Append one `Commitlog` row for the transaction's write set before commit.
/// A transaction with no writes (read-only) appends nothing.
pub(super) fn Fn(Write: &redb::WriteTransaction) -> Result<(), String> {
	let Writes: Vec<String> =
		Pending_Writes.with(|Cell| Cell.borrow_mut().drain(..).collect());

	if Writes.is_empty() {
		return Ok(());
	}

	let Digest = Projective::File::Digest_Of::Fn(&Writes.join("\n"));

	let mut Table = S!(Try(Write.open_table(
		Tabular::Storage::Table::Foundation::Store::Commitlog::Const
	)))?;

	let mut Seq: u64 = 1;

	if let Some((Last, _)) = S!(Try(Table.last()))? {
		if let Ok(Prev) = Last.value().parse::<u64>() {
			Seq = Prev + 1;
		}
	}

	let Row = crate::Flow::Commitlog::Type {
		Digest,

		Outcome: Some(String::from("Ok")),

		Reducer: Some(crate::Flow::Reducer::Active::Fn()),

		Seq,

		Writes,
	};

	let Bytes =
		S!(Try(crate::Foundation::Family::Codec::Encode(&Row.Key(), &Row)))?;

	S!(Try(Table.insert(Row.Key().as_str(), Bytes.as_slice())))?;

	let Table_Digest = Table_Digest::From_Table(&Table)?;

	let mut Meta = S!(Try(Write.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const
	)))?;

	let Schema_Row = serde_json::json!({
		"Schema": crate::Flow::Commitlog::SCHEMA,
		"Scope": "global"
	});

	let Schema_Bytes = S!(Try(crate::Foundation::Metadata::Encode(
		&Tabular::Storage::Table::Metadata_For::Fn("commitlog"),
		&Schema_Row
	)))?;

	S!(Try(Meta.insert(
		Tabular::Storage::Table::Metadata_For::Fn("commitlog").as_str(),
		Schema_Bytes.as_slice(),
	)))?;

	let Digest_Key = format!("Metadata/commitlog/digest");

	let Digest_Row = serde_json::json!({ "Digest": Table_Digest });

	let Digest_Bytes =
		S!(Try(crate::Foundation::Metadata::Encode(&Digest_Key, &Digest_Row)))?;

	S!(Try(Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())))?;

	// The commitlog is written straight into its table (it cannot call
	// `Write_Rows` from inside the commit path), so record its metadata and
	// canonical digest here, in the same transaction. The shared
	// `Table_Digest::From_Table` streams the table in key order without
	// copying every row into memory.

	Ok(())
}

use super::*;
