//! # LibraryStore::Family: one declaration per record family
//!
//! ## Contract
//!
//! - `Family!` MUST expand a family declaration to `Type`, `Key`, `Defaults`,
//!   `Validate`, `Write`, `Read`, `Consistent` and a `Descriptor` row.
//! - `Family::All` MUST be the registry checks, keys and renderers read instead
//!   of naming families by hand.
//! - `Family::Write_With` MUST replace one family table through its generated
//!   `Write` and record the scan counters in the projection's metadata row.
//! - `Family::Set_Digest` MUST seal a row set as SHA-256 over sorted
//!   `ID|Digest` lines.
//! - A row failing validation MUST be refused at write and reported by
//!   `Consistent`; a family without a check MUST be named by
//!   `Every_Family_Has_A_Consistent_Check`.
//!
//! ## Limits
//!
//! - Declaration macro plus generic read/write engine only; concrete families
//!   live in their own modules.
//! - No second registry and no hand-written per-family read/write.

use std::{cell::RefCell, path::Path, sync::OnceLock};

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Serialize, de::DeserializeOwned};

// The active write transaction of the current thread: a `Write_Rows` (or a
// reducer driving several writes) owns the transaction; every write and hook
// dispatch inside joins it, and an error drops it uncommitted so the whole
// unit rolls back.
thread_local! {
	static Active:RefCell<Option<redb::WriteTransaction>> =
		const { RefCell::new(None) };

	static Pending_Events:RefCell<
		Vec<TableDefinition<'static, &'static str, &'static [u8]>>,

	> = const { RefCell::new(Vec::new()) };

	static Pending_Writes:RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Append one `Commitlog` row for the transaction's write set before commit.
/// A transaction with no writes (read-only) appends nothing.
fn Record_Commitlog(Write:&redb::WriteTransaction) -> Result<(), String> {
	let Writes:Vec<String> =
		Pending_Writes.with(|Cell| Cell.borrow_mut().drain(..).collect());

	if Writes.is_empty() {
		return Ok(());
	}

	let Digest = Projective::File::Digest_Of(&Writes.join("\n"));

	let mut Table = S!(Try(Write.open_table(Tabular::Table::Commitlog)))?;

	let mut Seq:u64 = 1;

	if let Some((Last, _)) = S!(Try(Table.last()))? {
		if let Ok(Prev) = Last.value().parse::<u64>() {
			Seq = Prev + 1;
		}
	}

	let Row = crate::Commitlog::Type {
		Digest,

		Outcome:Some(String::from("Ok")),

		Reducer:Some(crate::Reducer::Active()),

		Seq,

		Writes,
	};

	let Bytes = S!(Try(serde_json::to_vec(&Row)))?;

	S!(Try(Table.insert(Row.Key().as_str(), Bytes.as_slice())))?;

	// The commitlog is written straight into its table (it cannot call
	// `Write_Rows` from inside the commit path), so record its metadata and
	// canonical digest here, in the same transaction. The table iterates in
	// key order already, so the digest is computed in one streaming pass
	// instead of copying every row into memory.
	use sha2::Digest as _;

	let mut Hasher = sha2::Sha256::new();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Hasher.update(Key.value().as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Value.value());

		Hasher.update([b'\n']);
	}

	let Table_Digest = Projective::File::Hex(&Hasher.finalize());

	let mut Meta = S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

	let Schema_Row = serde_json::json!({
		"Schema": crate::Commitlog::SCHEMA,
		"Scope": "global"
	});

	let Schema_Bytes = S!(Try(serde_json::to_vec(&Schema_Row)))?;

	S!(Try(Meta.insert(
		Tabular::Table::Metadata_For("commitlog").as_str(),
		Schema_Bytes.as_slice(),
	)))?;

	let Digest_Row = serde_json::json!({ "Digest": Table_Digest });

	let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

	let Digest_Key = format!("Metadata/commitlog/digest");

	S!(Try(Meta.insert(Digest_Key.as_str(), Digest_Bytes.as_slice())))?;

	Ok(())
}

/// Clear every event table written in the active transaction: event rows are
/// visible to hooks and reducers inside the transaction and gone at commit.
fn Clear_Events(Write:&redb::WriteTransaction) -> Result<(), String> {
	let Events:Vec<TableDefinition<'static, &'static str, &'static [u8]>> =
		Pending_Events.with(|Cell| Cell.borrow_mut().drain(..).collect());

	for At in Events {
		let mut Table = S!(Try(Write.open_table(At)))?;

		Table.retain(|_, _| false).map_err(|Problem| format!("{Problem}"))?;
	}

	Ok(())
}

/// Whether the operator opted into non-durable commits through
/// `LAND_STORE_DURABILITY=none`; read once per process, default `false`
/// (`Durability::Immediate`, the durable default).
///
/// A non-durable commit skips the fsync per commit, but it exists only in
/// this process's memory until a later durable commit: a crash or power loss
/// can lose it and leave `Knowledge.redb` at its previous commit. The store is
/// regenerable, so that trade-off is opt-in for build pipelines, never the
/// default.
fn Non_Durable() -> bool {
	static Opt_In:OnceLock<bool> = OnceLock::new();

	*Opt_In.get_or_init(|| {
		std::env::var("LAND_STORE_DURABILITY")
			.map(|Value| Value.eq_ignore_ascii_case("none"))
			.unwrap_or(false)
	})
}

/// Run `Work` inside one write transaction: every `Write_Rows` and hook
/// dispatch inside joins the same transaction; `Ok` commits, `Err` drops the
/// transaction (redb aborts it) so the whole unit is atomic. A nested call
/// joins the active transaction instead of opening a second one.
pub fn Txn<T>(
	Store:&Path,

	Work:impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Work();
	}

	let Inner = Tabular::Open::Write(Store)?;

	let mut Write = S!(Try(Inner.begin_write()))?;

	if Non_Durable() {
		// redb 5.0.1 refuses `Durability::None` in `SingleWriter` because
		// readers in other processes share the file and cannot see a commit
		// held only in this process's memory. Surface the refusal rather than
		// silently committing durably under an explicit opt-in.
		S!(Try(Write.set_durability(redb::Durability::None)))?;
	}

	Active.with(|Cell| *Cell.borrow_mut() = Some(Write));

	match Work() {
		Ok(Value) => {
			let Write = Active.with(|Cell| Cell.borrow_mut().take());

			if let Some(Write) = Write {
				Record_Commitlog(&Write)?;

				Clear_Events(&Write)?;

				S!(Try(Write.commit()))?;
			}

			drop(Inner);

			Ok(Value)
		},

		Err(Why) => {
			Active.with(|Cell| *Cell.borrow_mut() = None);

			Pending_Events.with(|Cell| Cell.borrow_mut().clear());

			Pending_Writes.with(|Cell| Cell.borrow_mut().clear());

			drop(Inner);

			Err(Why)
		},
	}
}

/// Replace a table's rows with the validated, JSON-encoded rows. When
/// `Projection` names `(projection, schema)`, the same transaction writes the
/// `Metadata/<projection>` row `{ Schema, Scope: "global" }`.
pub fn Write_Rows<T:Serialize>(
	Store:&Path,

	Name:&str,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Rows:&[T],

	Key:impl Fn(&T) -> String,

	Validate:impl Fn(&Path, &T) -> Result<(), String>,

	Projection:Option<(&'static str, &'static str)>,

	Append:bool,

	Scope:Option<fn(&T) -> String>,

	Event:bool,
) -> Result<usize, String> {
	// Validate before opening the write transaction: a cross-table validation
	// reads other tables, and redb refuses a second handle on the same file
	// while one is open.
	for Each in Rows {
		Validate(Store, Each)?;
	}

	// Two rows with the same key would silently overwrite one another: refused
	// before the write transaction opens.
	let mut Seen:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Each in Rows {
		let At = Key(Each);

		S!(Guard(
			Seen.insert(At.clone()),
			format!(
				"duplicate key `{At}`: a family table holds one row per key"
			)
		));
	}

	let Count = Rows.len();

	let Added:Vec<String> = Rows.iter().map(|Each| Key(Each)).collect();

	// Serialize every row before the transaction opens: JSON encoding of a
	// large table is a real share of a write, and doing it inside the
	// transaction would hold the single-writer lock for that whole time.
	let Encoded:Vec<(String, Vec<u8>)> = Rows
		.iter()
		.map(|Each| {
			let Row_Key = Key(Each);

			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			Ok((Row_Key, Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	// `Scope` names a field whose value is the key's first segment: only rows
	// owned by the incoming rows' scopes are replaced, the other scopes in the
	// same table survive.
	let Owners:Option<bbtree::unsync::BBTreeSet<String>> =
		Scope.map(|Scope| Rows.iter().map(|Each| Scope(Each)).collect());

	crate::Family::Txn(Store, || {
		let Removed_Raw =
			Write_Active(At, &Encoded, &Owners, Projection, Append)?;

		// A key removed and re-inserted in the same write is an update, not a
		// delete: the net removed set excludes the keys the write adds.
		let Removed:Vec<String> =
			Removed_Raw.into_iter().filter(|One| !Seen.contains(One)).collect();

		// The write set entry is `Name:Count` plus the added and removed keys
		// separated by unit/record separators, so a reader can diff rows per
		// commit (`Fanout::Changes_Of`).
		Pending_Writes.with(|Cell| {
			Cell.borrow_mut().push(format!(
				"{Name}:{Count}\u{1}{}\u{1}{}",
				Added.join("\u{2}"),
				Removed.join("\u{2}")
			));
		});

		if Event {
			Pending_Events.with(|Cell| Cell.borrow_mut().push(At));
		}

		// The reducers attached to this family (`After` / `Write`) run in the
		// same transaction; a hook failure aborts the write with it.
		crate::Hook::Dispatch(Store, Name, "After")?;

		Ok(())
	})?;

	Ok(Count)
}

/// The table-writing half of `Write_Rows`, inside the active transaction.
///
/// `Encoded` and `Owners` are computed before the transaction opens so the
/// single-writer lock is held only for the table writes themselves.
fn Write_Active(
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

			let mut Meta = S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

			S!(Try(Meta.insert(
				Tabular::Table::Metadata_For(Projection_Name).as_str(),
				Bytes.as_slice(),
			)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n`. An appending or
			// scoped write hashes the open table in one streaming pass; a
			// replacing write hashes the rows it already serialized.
			let Digest = if Append || Owners.is_some() {
				use sha2::Digest as _;

				let mut Hasher = sha2::Sha256::new();

				for Each in S!(Try(Table.iter()))? {
					let (RowKey, Value) = S!(Try(Each))?;

					Hasher.update(RowKey.value().as_bytes());

					Hasher.update([0u8]);

					Hasher.update(Value.value());

					Hasher.update([b'\n']);
				}

				Projective::File::Hex(&Hasher.finalize())
			} else {
				let mut Sorted = Encoded.to_vec();

				Sorted.sort_by(|A, B| A.0.cmp(&B.0));

				Digest_Rows(Sorted)
			};

			let Digest_Row = serde_json::json!({ "Digest": Digest });

			let Digest_Bytes = S!(Try(serde_json::to_vec(&Digest_Row)))?;

			// Keep the prior digest observable: the previous version's digest
			// is recorded beside the new one before it is replaced.
			let Digest_Key = format!("Metadata/{Projection_Name}/digest");

			let Prior:Option<Vec<u8>> =
				match S!(Try(Meta.get(Digest_Key.as_str())))? {
					Some(Value) => Some(Value.value().to_vec()),

					None => None,
				};

			if let Some(Prior) = Prior {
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

/// Read every row of a table, decoded and sorted by key. Inside an active
/// transaction the rows are read from that transaction (uncommitted writes are
/// visible to hooks); outside it, from a read-only snapshot.
pub fn Read_Rows<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	_Key:impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
	let mut Out:Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			if let Ok(Table) = Write.open_table(At) {
				for Each in
					Table.iter().map_err(|Problem| format!("{Problem}"))?
				{
					let (RowKey, Bytes) =
						Each.map_err(|Problem| format!("{Problem}"))?;

					let One:T = serde_json::from_slice(Bytes.value()).map_err(
						|Problem| {
							format!("row `{}`: {Problem}", RowKey.value())
						},
					)?;

					Out.push(One);
				}
			}

			Ok::<(), String>(())
		})?;
	} else {
		let Inner = Tabular::Open::Read(Store)?;

		let Read = S!(Try(Inner.begin_read()))?;

		if let Ok(Table) = Read.open_table(At) {
			for Each in Table.iter().map_err(|Problem| format!("{Problem}"))? {
				let (RowKey, Bytes) =
					Each.map_err(|Problem| format!("{Problem}"))?;

				let One:T = serde_json::from_slice(Bytes.value()).map_err(
					|Problem| format!("row `{}`: {Problem}", RowKey.value()),
				)?;

				Out.push(One);
			}
		}
	}

	// Rows were written with `Key(row)` as the redb key, and redb iterates
	// string keys in lexicographic order, so the result is already sorted by
	// key. Sorting again recomputed and allocated two key strings per
	// comparison.

	Ok(Out)
}

/// Read the rows of one table whose key lies in the inclusive range
/// `Start..=End`, from the active transaction when there is one else from a
/// read-only snapshot. The caller sorts or filters as needed.
pub fn Read_Range<T:DeserializeOwned>(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Start:&str,

	End:&str,
) -> Result<Vec<T>, String> {
	let mut Out:Vec<T> = Vec::new();

	if Active.with(|Cell| Cell.borrow().is_some()) {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			if let Ok(Table) = Write.open_table(At) {
				for Each in Table
					.range(Start..=End)
					.map_err(|Problem| format!("{Problem}"))?
				{
					let (RowKey, Bytes) =
						Each.map_err(|Problem| format!("{Problem}"))?;

					let One:T = serde_json::from_slice(Bytes.value()).map_err(
						|Problem| {
							format!("row `{}`: {Problem}", RowKey.value())
						},
					)?;

					Out.push(One);
				}
			}

			Ok::<(), String>(())
		})?;
	} else {
		let Inner = Tabular::Open::Read(Store)?;

		let Read = S!(Try(Inner.begin_read()))?;

		if let Ok(Table) = Read.open_table(At) {
			for Each in Table
				.range(Start..=End)
				.map_err(|Problem| format!("{Problem}"))?
			{
				let (RowKey, Bytes) =
					Each.map_err(|Problem| format!("{Problem}"))?;

				let One:T = serde_json::from_slice(Bytes.value()).map_err(
					|Problem| format!("row `{}`: {Problem}", RowKey.value()),
				)?;

				Out.push(One);
			}
		}
	}

	Ok(Out)
}

/// Read one `Metadata` table value by key: from the active transaction when
/// there is one (a check running inside a reducer sees its uncommitted
/// writes), else from a read-only snapshot.
pub fn Read_Metadata(Store:&Path, Key:&str) -> Result<Option<Vec<u8>>, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			let Table = S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

			let Value =
				Table.get(Key).map_err(|Problem| format!("{Problem}"))?;

			Ok(Value.map(|Each| Each.value().to_vec()))
		});
	}

	if !Store.is_file() {
		return Ok(None);
	}

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(Tabular::Table::Metadata) else {
		return Ok(None);
	};

	let Value = Table.get(Key).map_err(|Problem| format!("{Problem}"))?;

	Ok(Value.map(|Each| Each.value().to_vec()))
}

/// Write one metadata row (`Metadata/<...>`), inside the active transaction
/// when one exists, otherwise in its own committed transaction.
pub fn Write_Metadata(
	Store:&Path,

	Key:&str,

	Value:&serde_json::Value,
) -> Result<(), String> {
	let Bytes = S!(Try(serde_json::to_vec(Value)))?;

	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			let mut Table =
				S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

			S!(Try(Table.insert(Key, Bytes.as_slice())))?;

			Ok(())
		});
	}

	let DB = Tabular::Open::Write(Store)?;

	let Write = S!(Try(DB.begin_write()))?;

	{
		let mut Table = S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

		S!(Try(Table.insert(Key, Bytes.as_slice())))?;
	}

	S!(Try(Write.commit()))?;

	Ok(())
}

/// Replace one family table with the rows a derivation produced and record the
/// scan counters in the projection's metadata row.
pub fn Write_With<T>(
	Store:&Path,

	Row:&[T],

	Schema:&str,

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,

	Write_Rows:fn(&Path, &[T]) -> Result<usize, String>,
) -> Result<usize, String> {
	let Count = Write_Rows(Store, Row)?;

	let Metadata = serde_json::json!({
		"Derivation":Derivation,
		"Projection":Projection,
		"Scanned":Scanned,
		"Schema":Schema,
		"Scope":"global",
		"Skipped":Skipped,
	});

	Write_Metadata(
		Store,
		&Tabular::Table::Metadata_For(Projection),
		&Metadata,
	)?;

	Ok(Count)
}

/// The seal of a row set: SHA-256 over `ID|Digest` lines sorted by `ID`.
pub fn Set_Digest<T>(
	Rows:&[T],

	ID:impl Fn(&T) -> &str,

	Digest:impl Fn(&T) -> &str,
) -> String {
	let mut Lines:Vec<String> = Rows
		.iter()
		.map(|Each| format!("{}|{}", ID(Each), Digest(Each)))
		.collect();

	Lines.sort();

	Projective::File::Digest_Of(&Lines.join("\n"))
}

/// Whether one row exists in a table by key: a direct lookup, not a full read.
/// Transaction-aware like `Read_Rows`.
pub fn Has_Row(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Key:&str,
) -> Result<bool, String> {
	if Active.with(|Cell| Cell.borrow().is_some()) {
		return Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow.as_ref().unwrap();

			let Table = S!(Try(Write.open_table(At)))?;

			let Found = Table
				.get(Key)
				.map_err(|Problem| format!("{Problem}"))?
				.is_some();

			Ok(Found)
		});
	}

	if !Store.is_file() {
		return Ok(false);
	}

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(At) else {
		return Ok(false);
	};

	let Found =
		Table.get(Key).map_err(|Problem| format!("{Problem}"))?.is_some();

	Ok(Found)
}

/// The families exposed to consumers and `Generated/` (`Visibility: Public`).
pub fn Public() -> Vec<Tabular::Descriptor::Descriptor> {
	All().into_iter().filter(|Each| Each.Visibility == "Public").collect()
}

/// The server-side-only families (`Visibility: Internal`).
pub fn Internal() -> Vec<Tabular::Descriptor::Descriptor> {
	All().into_iter().filter(|Each| Each.Visibility == "Internal").collect()
}

/// The registry of declared families. A new family is one `Family!`
/// declaration and one line here.
pub fn All() -> Vec<Tabular::Descriptor::Descriptor> {
	vec![
		crate::Error::Descriptor(),
		crate::Need::Descriptor(),
		crate::Terminal::Descriptor(),
		crate::Selection::Descriptor(),
		crate::Constraint::Descriptor(),
		crate::Capability::Descriptor(),
		crate::Composition::Descriptor(),
		crate::Route::Descriptor(),
		crate::Feature::Descriptor(),
		crate::StateFamily::Descriptor(),
		crate::Event::Descriptor(),
		crate::State::Descriptor(),
		crate::Delta::Descriptor(),
		crate::Position::Descriptor(),
		crate::Env::Descriptor(),
		crate::Require::Descriptor(),
		crate::Policy::Descriptor(),
		crate::Round::Descriptor(),
		crate::Reference::Descriptor(),
		crate::Extension::Descriptor(),
		crate::Workaround::Descriptor(),
		crate::Obligation::Descriptor(),
		crate::Placement::Descriptor(),
		crate::ExtensionPoint::Descriptor(),
		crate::Keybinding::Descriptor(),
		crate::Menu::Descriptor(),
		crate::Boundary::Descriptor(),
		crate::Decision::Descriptor(),
		crate::Substitution::Descriptor(),
		crate::Port::Descriptor(),
		crate::Step::Descriptor(),
		crate::Tree::Descriptor(),
		crate::Adapter::Descriptor(),
		crate::Candidate::Descriptor(),
		crate::Tool::Descriptor(),
		crate::Session::Descriptor(),
		crate::Turn::Descriptor(),
		crate::FactKind::Descriptor(),
		crate::Mined::Descriptor(),
		crate::Host::Descriptor(),
		crate::Host::Entry::Descriptor(),
		crate::Hook::Descriptor(),
		crate::Schedule::Descriptor(),
		crate::Connection::Descriptor(),
		crate::Commitlog::Descriptor(),
		crate::Freeze::Descriptor(),
		crate::Lock::Descriptor(),
		crate::View::Descriptor(),
		crate::ProducedBy::Descriptor(),
		crate::Concept::Descriptor(),
		crate::Column::Descriptor(),
		crate::Filter::Descriptor(),
		crate::Listener::Descriptor(),
		crate::Index::Descriptor(),
		crate::Consumer::Descriptor(),
		crate::Mechanism::Descriptor(),
		crate::Surface::Descriptor(),
		crate::Rule::Descriptor(),
		crate::Probe::Descriptor(),
		crate::Host::Contract::Descriptor(),
		crate::Host::Provider::Descriptor(),
		crate::Host::Override::Descriptor(),
		crate::Host::Substitution::Descriptor(),
		crate::Export::Descriptor(),
		crate::Dialect::Descriptor(),
		crate::Proposal::Descriptor(),
		crate::Reading::Descriptor(),
		crate::Provider::Descriptor(),
		crate::Transition::Descriptor(),
		crate::ControlFlow::Descriptor(),
		crate::FlowProjection::Descriptor(),
		crate::S2::Cell::Descriptor(),
		crate::S2::Shape::Descriptor(),
		crate::S2::Invocation::Descriptor(),
		crate::S2::Sequence::Descriptor(),
		crate::S2::Flow::Descriptor(),
		crate::S2::Link::Descriptor(),
		crate::Host::Template::Descriptor(),
		crate::S2::Policy::Descriptor(),
		crate::Change::Descriptor(),
		crate::Channel::Descriptor(),
		crate::Check::Descriptor(),
		crate::Command::Descriptor(),
		crate::Condition::Descriptor(),
		crate::Key::Descriptor(),
		crate::Machine::Descriptor(),
		crate::Manifest::Descriptor(),
		crate::Plan::Descriptor(),
		crate::Proxy::Descriptor(),
		crate::Rail::Descriptor(),
		crate::Receipt::Descriptor(),
		crate::Reducer::Descriptor(),
		crate::Reduction::Descriptor(),
		crate::Requirement::Descriptor(),
		crate::Schema::Descriptor(),
		crate::Service::Descriptor(),
		crate::Subscription::Descriptor(),
	]
}

/// Declare one record family: struct, key, defaults, validation, table
/// read/write, consistency check and its descriptor row.
#[macro_export]
macro_rules! Family {

	(
		$Name:ident,

		Schema: $Schema:literal,

		Table: $Table:ident,

		Title: $Title:literal,

		$(Projection: $Projection:literal,)?
		$(Visibility: $Visibility:ident,)?
		$(Event: $Event:literal,)?
		$(Key_Mode: $Keys:ident,)?
		$(Append: $Append:literal,)?
		$(Scope_By: $Scope_By:ident,)?
		Field { $( $(#[$Field_Meta:meta])* $Field:ident : $Ty:ty ),* $(,)? },

		Key: $Key:expr,

		Defaults: $Defaults:expr,

		Validate: $Validate:expr,

		Message: $Message:literal $(,)?
	) => {
		pub const SCHEMA:&str = $Schema;

		#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
		pub struct Type {
			$( $(#[$Field_Meta])* pub $Field : $Ty ,)*
		}

		impl Type {
			pub fn Key(&self) -> String { ($Key)(self) }
		}

		pub fn Defaults() -> Vec<Type> { $Defaults }

		pub fn Validate(Store:&std::path::Path, Each:&Type) -> Result<(), String> {
			($Validate)(Store, Each)
		}

		pub fn Write(Store:&std::path::Path, Rows:&[Type]) -> Result<usize, String> {
			$crate::Family::Write_Rows(
				Store,

				stringify!($Name),

				Tabular::Table::$Table,

				Rows,

				|Each: &Type| Each.Key(),

				|Store: &std::path::Path, Each: &Type| Validate(Store, Each),

				None $(.or(Some(($Projection, SCHEMA))))?,

				false $(|| $Append)?,

				None $(.or(Some((|Each: &Type| Each.$Scope_By.clone()) as fn(&Type) -> String)))?,

				false $(|| $Event)?,
			)
		}

		pub fn Read(Store:&std::path::Path) -> Result<Vec<Type>, String> {
			$crate::Family::Read_Rows(
				Store,

				Tabular::Table::$Table,

				|Each: &Type| Each.Key(),
			)
		}

		pub fn Consistent(
			Store:&std::path::Path,
		) -> Result<Vec<(String, String)>, String> {
			let mut Out:Vec<(String, String)> = Vec::new();

			for Each in Read(Store)? {
				if let Err(Why) = Validate(Store, &Each) {
					Out.push((Each.Key(), Why));
				}
			}

			Ok(Out)
		}

		pub fn JSON_Rows(
			Store:&std::path::Path,
		) -> Result<Vec<serde_json::Value>, String> {
			let mut Out:Vec<serde_json::Value> = Vec::new();

			for Each in Read(Store)? {
				Out.push(
					S!(Try(serde_json::to_value(&Each)))?,
				);
			}

			Ok(Out)
		}

		pub fn Eval(
			Store:&std::path::Path,

			ID:&str,
		) -> Result<Option<String>, String> {
			for Each in Read(Store)? {
				if Each.Key() == ID {
					let Value = S!(Try(serde_json::to_value(&Each)))?;

					let mut Out = Hosted::Text::Builder::New();

					Out.Text(&format!(
						"{} {}",

						stringify!($Name),

						Each.Key()
					));

					for Field in &[$( stringify!($Field) ),*] {
						let Text = match Value.get(*Field) {
							Some(serde_json::Value::String(Text)) => {
								Text.clone()
							},

							Some(serde_json::Value::Array(Item)) => Item
								.iter()
								.map(|One| match One {
									serde_json::Value::String(Text) => {
										Text.clone()
									},

									Other => Other.to_string(),
								})
								.collect::<Vec<_>>()
								.join(","),

							Some(Other) => Other.to_string(),

							None => String::new(),
						};

						Out.Text(&format!(
							" {}={}",

							Field.to_lowercase(),

							Text
						));
					}

					return Ok(Some(Out.Finish()));
				}
			}

			Ok(None)
		}

		pub fn Descriptor() -> Tabular::Descriptor::Descriptor {
			Tabular::Descriptor::Descriptor {
				Name: stringify!($Name),

				Schema: SCHEMA,

				Table: Tabular::Table::$Table,

				Subject: concat!("Substrate/Store::", stringify!($Name)),

				Reads: &[stringify!($Name)],

				Message: $Message,

				Title: $Title,

				Projection: None $(.or(Some($Projection)))?,

				Visibility: {
					#[allow(unused_mut, unused_assignments)]
					let mut V = "Public";

					$( V = stringify!($Visibility); )?

					V
				},

				Event: false $(|| $Event)?,

				Field: &[$( stringify!($Field) ),*],

				Check: concat!(stringify!($Name), "_Consistent"),

				Count: |Store: &std::path::Path| Read(Store).map(|Rows| Rows.len()),

				IDs: |Store: &std::path::Path| {
					Read(Store).map(|Rows| Rows.into_iter().map(|Each| Each.Key()).collect())
				},

				Key_Mode: {
					#[allow(unused_mut, unused_assignments)]
					let mut Mode = Tabular::Descriptor::Key_Mode::Full;

					$( Mode = Tabular::Descriptor::Key_Mode::$Keys; )?

					Mode
				},

				Rows: JSON_Rows,

				Eval: Eval,

				Consistent: Consistent,
			}
		}
	};
}

/// Whether the current thread is inside an active store transaction.
pub fn In_Txn() -> bool { Active.with(|Cell| Cell.borrow().is_some()) }

/// Run `Work` with this thread's active write transaction, opening one when
/// none is active (the transaction commits when `Work` returns `Ok`).
///
/// Use this for a write that may run top-level or inside a reducer's
/// transaction (`Family::Txn`): opening a second `Database` on the same file
/// in the same process is refused by redb even though this thread already
/// holds the transaction, so the held handle is reused instead.
pub fn Txn_Write<T>(
	Store:&Path,

	Work:impl FnOnce(&redb::WriteTransaction) -> Result<T, String>,
) -> Result<T, String> {
	Txn(Store, || {
		Active.with(|Cell| {
			let Borrow = Cell.borrow();

			let Write = Borrow
				.as_ref()
				.ok_or_else(|| String::from("write outside a transaction"))?;

			Work(Write)
		})
	})
}

/// Write encoded rows into one table inside the active transaction, or in a
/// transaction of its own when none is active.
///
/// A caller already inside `Family::Txn` must use this instead of
/// `Tabular::Open::Write`: redb refuses a second open of the same store even
/// inside the process that holds it.
pub fn Write_Encoded(
	Store:&Path,

	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Encoded:&[(String, Vec<u8>)],
) -> Result<usize, String> {
	if !In_Txn() {
		let Inner = Tabular::Open::Write(Store)?;

		let Write = S!(Try(Inner.begin_write()))?;

		{
			let mut Table = S!(Try(Write.open_table(At)))?;

			for (Key, Bytes) in Encoded {
				S!(Try(Table.insert(Key.as_str(), Bytes.as_slice())))?;
			}
		}

		S!(Try(Write.commit()))?;

		return Ok(Encoded.len());
	}

	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		let mut Table = S!(Try(Write.open_table(At)))?;

		for (Key, Bytes) in Encoded {
			S!(Try(Table.insert(Key.as_str(), Bytes.as_slice())))?;
		}

		Ok(Encoded.len())
	})
}

/// Filter rows by a predicate and sort by a projected key: the shared body of
/// every `For_*` / `Reading` helper.
pub fn Select<T, K:Ord>(
	Rows:Vec<T>,

	Predicate:impl Fn(&T) -> bool,

	Key:impl Fn(&T) -> K,
) -> Vec<T> {
	Tabular::Select::Select(Rows, Predicate, Key)
}

/// Sort rows in place by a projected key: the shared tail of every `For_*`
/// / `Reading` helper.
pub fn Sort_By<T, K:Ord>(Rows:&mut [T], Key:impl Fn(&T) -> K) {
	Tabular::Select::Sort_By(Rows, Key);
}

/// SHA-256 over `(key, bytes)` pairs sorted by key: the family's canonical
/// digest.
pub fn Digest_Rows(Rows:Vec<(String, Vec<u8>)>) -> String {
	Operational::Seal::Digest_Rows(Rows)
}

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists).
pub fn Table_Digest(Store:&Path, Name:&str) -> Result<String, String> {
	let Families = All();

	let One =
		S!(Let_Some(Families.iter().find(|Each| Each.Name == Name), One, {
			return Err(format!("unknown family '{Name}'"));
		}));

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Table = Compositional::Recover! {
		Result: Read.open_table(One.Table),

		Miss: return Ok(String::new()),
	};

	let mut Rows:Vec<(String, Vec<u8>)> = Vec::new();

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Rows.push((Key.value().to_string(), Value.value().to_vec()));
	}

	Ok(Digest_Rows(Rows))
}

/// The digest recorded for a family in `Metadata/<Family>/digest`, if any.
pub fn Stored_Digest(Store:&Path, Name:&str) -> Result<Option<String>, String> {
	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Meta = Compositional::Recover! {
		Result: Read.open_table(Tabular::Table::Metadata),

		Miss: return Ok(None),
	};

	let Key = format!("Metadata/{Name}/digest");

	let Found:Option<Vec<u8>> = match S!(Try(Meta.get(Key.as_str())))? {
		Some(Value) => Some(Value.value().to_vec()),

		None => None,
	};

	match Found {
		Some(Bytes) => {
			let JSON:serde_json::Value =
				S!(Try(serde_json::from_slice(&Bytes)))?;

			Ok(S!(JSON.get("Digest") |> Texted |> Map(|Each| Each.to_string())))
		},

		None => Ok(None),
	}
}

/// Recompute and record `Metadata/<Projection>/digest` for every non-empty
/// family, so a table written before its declaration carried a `Projection`
/// still gets its canonical digest.
pub fn Rehash(Store:&Path) -> Result<usize, String> {
	let Families = All();

	let mut Digests:Vec<(String, String)> = Vec::new();

	for One in &Families {
		let Projection = S!(Let_Some(One.Projection, Projection, {
			continue;
		}));

		let Rows = (One.Count)(Store).unwrap_or(0);

		if Rows == 0 {
			continue;
		}

		let Digest = Table_Digest(Store, One.Name)?;

		Digests.push((Projection.to_string(), Digest));
	}

	if Digests.is_empty() {
		return Ok(0);
	}

	let Inner = Tabular::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Meta = S!(Try(Write.open_table(Tabular::Table::Metadata)))?;

		for (Projection, Digest) in &Digests {
			let Bytes = S!(Try(serde_json::to_vec(
				&serde_json::json!({ "Digest": Digest })
			)))?;

			S!(Try(Meta.insert(
				format!("Metadata/{Projection}/digest").as_str(),
				Bytes.as_slice(),
			)))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Digests.len())
}
