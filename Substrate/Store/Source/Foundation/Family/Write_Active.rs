//! # LibraryStore::Foundation::Family::Write_Active

/// The table-writing half of `Write_Rows` and `Replace_Encoded`, inside the
/// active transaction.
///
/// `Encoded` and `Owners` are computed before the transaction opens so the
/// single-writer lock is held only for the row writes themselves. A replacing
/// write whose incoming canonical digest already equals the stored projection
/// digest and whose projection metadata exists skips the table entirely; a
/// changed table inserts only rows whose stored bytes differ and removes keys
/// the write no longer owns. The incoming canonical digest streams the encoded
/// rows in sorted-index order without cloning the table. Returns the removed
/// keys and the number of rows inserted or replaced.
pub(super) fn Fn(
	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded:&[(String, Vec<u8>)],

	Owners:&Option<bbtree::unsync::BBTreeSet<String>>,

	Projection:Option<(&'static str, &'static str)>,

	Append:bool,
) -> Result<(Vec<String>, usize), String> {

	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		// A replacing write knows its canonical digest from the encoded rows
		// before it touches the table.
		let Incoming_Digest =
			if Projection.is_some() && !Append && Owners.is_none() {
				Some(Digest_Rows::Fn(Encoded))
			} else {
				None
			};

		// An unchanged row set needs no table scan, lookup or write: the stored
		// digest and projection metadata are the proof that the table already
		// holds exactly these rows.
		if let (Some((Projection_Name, _)), Some(Incoming_Digest)) =
			(Projection, Incoming_Digest.as_deref())

		{
			let Metadata_Key =
				Tabular::Storage::Table::Metadata_For::Fn(Projection_Name);

			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let Meta = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Stored_Digest:Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			let Has_Metadata =
				S!(Try(Meta.get(Metadata_Key.as_str())))?.is_some();

			let Current = Stored_Digest
				.as_deref()
				.and_then(|Bytes| {
					serde_json::from_slice::<serde_json::Value>(Bytes).ok()
				})
				.and_then(|Value| {
					Value
						.get("Digest")
						.and_then(serde_json::Value::as_str)
						.map(str::to_string)
				})
				.is_some_and(|Value| Value == Incoming_Digest);

			if Current && Has_Metadata {
				return Ok((Vec::new(), 0));
			}
		}

		let mut Table = S!(Try(Write.open_table(At)))?;

		let Incoming:bbtree::unsync::BBTreeSet<&str> =
			Encoded.iter().map(|(Key, _)| Key.as_str()).collect();

		let Existing_Count = S!(Try(Table.len()))?;

		let mut Removed:Vec<String> = Vec::new();

		let mut Written = 0usize;

		let mut Missing = 0usize;

		for (Row_Key, Bytes) in Encoded {
			let (Unchanged, Found) = match S!(Try(Table.get(Row_Key.as_str())))?
			{
				Some(Existing) => (Existing.value() == Bytes.as_slice(), true),

				None => (false, false),
			};

			if Unchanged {
				continue;
			}

			S!(Try(Table.insert(Row_Key.as_str(), Bytes.as_slice())))?;

			Written += 1;

			if !Found {
				Missing += 1;
			}
		}

		if !Append {
			// Keep every incoming key and drop only the rows the write no
			// longer owns; an unchanged row is never deleted and re-inserted.
			match Owners {
				Some(Owners) => {
					S!(Try(Table.retain(|One, _| {
						let First = One.split('/').next().unwrap_or("");

						if Owners.contains(First) && !Incoming.contains(One) {
							Removed.push(One.to_string());

							false
						} else {
							true
						}
					})))?;
				},

				// Every incoming key already existed and the counts agree, so
				// the key sets are equal and no stale key can exist; skip the
				// full table scan.
				None if Missing == 0
					&& Existing_Count as usize == Encoded.len() => {},

				None => {
					S!(Try(Table.retain(|One, _| {
						if !Incoming.contains(One) {
							Removed.push(One.to_string());

							false
						} else {
							true
						}
					})))?;
				},
			}
		}

		if let Some((Projection_Name, Schema)) = Projection {
			let Metadata =
				serde_json::json!({ "Schema": Schema, "Scope": "global" });

			let Bytes = S!(Try(serde_json::to_vec(&Metadata)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n`. A replacing write uses
			// the digest it already computed from the encoded rows; an
			// appending or scoped write hashes the open table in one streaming
			// pass.
			let Digest = match Incoming_Digest {
				Some(Digest) => Digest,

				None => {
					let mut Hasher = Hosted::Digest::Stream::Struct::New();

					for Each in S!(Try(Table.iter()))? {
						let (RowKey, Value) = S!(Try(Each))?;

						Hasher.Update(RowKey.value().as_bytes());

						Hasher.Update(&[0u8]);

						Hasher.Update(Value.value());

						Hasher.Update(&[b'\n']);
					}

					Hasher.Finish()
				},
			};

			let Metadata_Key =
				Tabular::Storage::Table::Metadata_For::Fn(Projection_Name);

			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let mut Meta = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Stored_Digest:Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			let Has_Metadata =
				S!(Try(Meta.get(Metadata_Key.as_str())))?.is_some();

			let Current = Stored_Digest
				.as_deref()
				.and_then(|Bytes| {
					serde_json::from_slice::<serde_json::Value>(Bytes).ok()
				})
				.and_then(|Value| {
					Value
						.get("Digest")
						.and_then(serde_json::Value::as_str)
						.map(str::to_string)
				})
				.is_some_and(|Value| Value == Digest);

			// The digest and projection metadata are published only when the
			// table content or the metadata changed; an unchanged table keeps
			// its stored digest and its version chain untouched.
			if !(Current && Has_Metadata) {
				S!(Try(Meta.insert(Metadata_Key.as_str(), Bytes.as_slice())))?;

				// Keep the prior digest observable: the previous version's
				// digest is recorded beside the new one before it is replaced.
				if let Some(Prior) = Stored_Digest {
					S!(Try(Meta.insert(
						format!("Metadata/{Projection_Name}/previous").as_str(),

						Prior.as_slice(),
					)))?;

					// The version chain: every digest this table ever held,
					// oldest first, bounded to the last 32 entries. A reader
					// can walk the chain to see which version a digest belonged
					// to.
					let History_Key =
						format!("Metadata/{Projection_Name}/history");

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

				let Digest_Row = serde_json::json!({ "Digest": Digest });

				let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

				S!(Try(
					Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())
				))?;
			}
		}

		Ok((Removed, Written))
	})
}

use redb::ReadableTableMetadata;

use super::*;
