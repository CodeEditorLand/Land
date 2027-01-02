//! # LibraryStore::Foundation::Family::Write_Active: the table-writing half of `Write_Rows` and `Replace_Encoded`, inside the active transaction

/// The table-writing half of `Write_Rows` and `Replace_Encoded`, inside the
/// active transaction.
///
/// `Encoded`, `Owners` and the replacing write's `Plan` are computed before
/// the transaction opens so the single-writer lock is held only for the row
/// writes themselves. A replacing write whose incoming canonical digest
/// already equals the stored projection digest and whose projection metadata
/// exists skips the table entirely; a changed table applies the shared
/// `Row_Diff` pass (insert only rows whose stored bytes differ, remove keys the
/// write no longer owns) in the same key-sorted order the digest was computed
/// in. Returns the removed keys and the number of rows inserted or replaced.
pub(super) fn Fn(
	At: TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded: &[(String, Vec<u8>)],

	Owners: &Option<bbtree::unsync::BBTreeSet<String>>,

	Projection: Option<(&'static str, &'static str)>,

	Append: bool,

	Plan: Option<&Row_Diff::Plan>,
) -> Result<(Vec<String>, usize), String> {
	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		let Incoming_Digest = Plan.map(|Each| Each.Digest());

		// An unchanged row set needs no table scan, lookup or write: the stored
		// digest and projection metadata are the proof that the table already
		// holds exactly these rows.
		if let (Some((Projection_Name, _)), Some(Incoming_Digest)) =
			(Projection, Incoming_Digest)
		{
			let Metadata_Key =
				Tabular::Storage::Table::Metadata_For::Fn(Projection_Name);

			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let Meta = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Stored_Digest: Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			let Has_Metadata =
				S!(Try(Meta.get(Metadata_Key.as_str())))?.is_some();

			let Current = Stored_Digest
				.as_deref()
				.and_then(|Bytes| {
					crate::Foundation::Metadata::Decode(Bytes).ok()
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

		let Outcome = Row_Diff::Apply(
			&mut Table,
			Encoded,
			Plan.map(|Each| Each.Order()),
			Append,
			Owners.as_ref(),
		)?;

		let Removed = Outcome.Removed;

		let Written = Outcome.Written;

		if let Some((Projection_Name, Schema)) = Projection {
			let Metadata =
				serde_json::json!({ "Schema": Schema, "Scope": "global" });

			let Metadata_Key =
				Tabular::Storage::Table::Metadata_For::Fn(Projection_Name);

			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let Bytes = S!(Try(crate::Foundation::Metadata::Encode(
				&Metadata_Key,
				&Metadata
			)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n`. A replacing write uses
			// the plan's digest; an appending or scoped write hashes the open
			// table in one streaming pass.
			let Digest = match Plan {
				Some(Plan) => Plan.Digest().to_string(),

				None => Table_Digest::From_Table(&Table)?,
			};

			let mut Meta = S!(Try(Write.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const
			)))?;

			let Stored_Digest: Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			let Has_Metadata =
				S!(Try(Meta.get(Metadata_Key.as_str())))?.is_some();

			let Current = Stored_Digest
				.as_deref()
				.and_then(|Bytes| {
					crate::Foundation::Metadata::Decode(Bytes).ok()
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

					let mut History: Vec<String> =
						match S!(Try(Meta.get(History_Key.as_str())))? {
							Some(Value) => {
								crate::Foundation::Metadata::Decode(
									Value.value(),
								)
								.ok()
								.and_then(|Each| Each.get("History").cloned())
								.and_then(|Each| {
									serde_json::from_value::<Vec<String>>(Each)
										.ok()
								})
								.unwrap_or_default()
							},

							None => Vec::new(),
						};

					let Prior_Digest: String = S!(Digest(&Prior, "Digest"));

					if !Prior_Digest.is_empty() {
						History.push(Prior_Digest);

						if History.len() > 32 {
							let Start = History.len() - 32;

							History.drain(..Start);
						}

						let Bytes =
							S!(Try(crate::Foundation::Metadata::Encode(
								&History_Key,
								&serde_json::json!({ "History": History })
							)))?;

						S!(Try(
							Meta.insert(History_Key.as_str(), Bytes.as_slice())
						))?;
					}
				}

				let Digest_Row = serde_json::json!({ "Digest": Digest });

				let Digest_Bytes =
					S!(Try(crate::Foundation::Metadata::Encode(
						&Digest_Key,
						&Digest_Row
					)))?;

				S!(Try(
					Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())
				))?;
			}
		}

		Ok((Removed, Written))
	})
}

use super::*;
