//! # LibraryStore::Foundation::Family::Write_Active

/// The table-writing half of `Write_Rows`, inside the active transaction.
///
/// `Encoded` and `Owners` are computed before the transaction opens so the
/// single-writer lock is held only for the table writes themselves.
pub(super) fn Fn(
	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded:&[(String, Vec<u8>)],

	Owners:&Option<bbtree::unsync::BBTreeSet<String>>,

	Projection:Option<(&'static str, &'static str)>,

	Append:bool,
) -> Result<Vec<String>, String> {
	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		let mut Table = S!(Try(Write.open_table(At)))?;

		let mut Removed:Vec<String> = Vec::new();

		if !Append {
			// `retain` drops every replaced key in one pass instead of one
			// `remove` call per row: a replacing write of a large table
			// otherwise holds the single-writer lock while it deletes and
			// re-inserts every row.
			match Owners {
				Some(Owners) => {
					S!(Try(Table.retain(|One, _| {
						let First = One.split('/').next().unwrap_or("");

						if Owners.contains(First) {
							Removed.push(One.to_string());

							false
						} else {
							true
						}
					})))?;
				},

				None => {
					S!(Try(Table.retain(|One, _| {
						Removed.push(One.to_string());

						false
					})))?;
				},
			}
		}

		for (Row_Key, Bytes) in Encoded {
			S!(Try(Table.insert(Row_Key.as_str(), Bytes.as_slice())))?;
		}

		if let Some((Projection_Name, Schema)) = Projection {
			let Metadata =
				serde_json::json!({ "Schema": Schema, "Scope": "global" });

			let Bytes = S!(Try(serde_json::to_vec(&Metadata)))?;

			let mut Meta = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			S!(Try(Meta.insert(
				Tabular::Storage::Table::Metadata_For::Fn(Projection_Name)
					.as_str(),
				Bytes.as_slice(),
			)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n`. An appending or
			// scoped write hashes the open table in one streaming pass; a
			// replacing write hashes the rows it already serialized.
			let Digest = if Append || Owners.is_some() {
				let mut Hasher = sha2::Sha256::new();

				for Each in S!(Try(Table.iter()))? {
					let (RowKey, Value) = S!(Try(Each))?;

					Hasher.update(RowKey.value().as_bytes());

					Hasher.update([0u8]);

					Hasher.update(Value.value());

					Hasher.update([b'\n']);
				}

				use sha2::Digest as _;

				Projective::File::Hex::Fn(&Hasher.finalize())
			} else {
				let mut Sorted = Encoded.to_vec();

				Sorted.sort_by(|A, B| A.0.cmp(&B.0));

				Digest_Rows::Fn(Sorted)
			};

			let Digest_Row = serde_json::json!({ "Digest": Digest });

			let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

			// Keep the prior digest observable: the previous version's digest
			// is recorded beside the new one before it is replaced.
			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			if let Some(Prior) = {
				let Eliminated:Option<Vec<u8>> =
					match S!(Try(Meta.get(Digest_Key.as_str())))? {
						Some(Value) => Some(Value.value().to_vec()),

						None => None,
					};

				Eliminated
			} {
				S!(Try(Meta.insert(
					format!("Metadata/{Projection_Name}/previous").as_str(),
					Prior.as_slice(),
				)))?;

				// The version chain: every digest this table ever held, oldest
				// first, bounded to the last 32 entries. A reader can walk the
				// chain to see which version a digest belonged to.
				let History_Key = format!("Metadata/{Projection_Name}/history");

				let mut History:Vec<String> =
					match S!(Try(Meta.get(History_Key.as_str())))? {
						Some(Value) => {
							S!(serde_json::from_slice(Value.value()) |> Default)
						},

						None => Vec::new(),
					};

				let Prior_Digest:String = S!(Digest(&Prior, "Digest"));

				if !Prior_Digest.is_empty() {
					History.push(Prior_Digest);

					if History.len() > 32 {
						let Start = History.len() - 32;

						History.drain(..Start);
					}

					let Bytes = S!(Try(serde_json::to_vec(&History)))?;

					S!(Try(
						Meta.insert(History_Key.as_str(), Bytes.as_slice())
					))?;
				}
			}

			S!(Try(Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())))?;
		}

		Ok(Removed)
	})
}

use super::*;
