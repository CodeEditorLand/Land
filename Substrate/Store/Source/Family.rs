//! # Store::Family: one declaration per record family
//!
//! ## What this is
//!
//! The `Family!` declaration: a family names its schema, its table, its
//! fields, its key, its defaults and its validation, and the macro expands to
//! the `Type` struct, `Key`, `Defaults`, `Validate`, `Write`, `Read`,
//! `Consistent` and a `Descriptor` row. `Family::All` is the registry the
//! checks, the keys and the renderers read instead of naming families by hand.
//!
//! ## Why it exists
//!
//! Every family used to repeat the same ~150 lines of table open, scoped
//! replace, JSON encode/decode, sort and field validation, and each check was
//! written out again in `Check::Run`. One declaration makes a new family a
//! declaration plus a registration line, and makes "every family has a
//! consistent check" a question over the registry rather than a hope.
//!
//! ## What it refuses
//!
//! - A row that fails the family's validation: refused at write and reported by
//!   `Consistent`.
//! - A family without a check: `Every_Family_Has_A_Consistent_Check` names it.

use std::{cell::RefCell, path::Path};

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use serde::{Serialize, de::DeserializeOwned};

/// How a family contributes to `Key::Collect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key_Mode {
	/// One key per row (the default).
	Full,

	/// One key per table: `<Count>@<digest12>` over the sorted row keys.
	Summary,

	/// No keys.
	None,
}

/// One family's declaration: what it is, where it lives, and how to check it.
pub struct Descriptor {
	/// The family name (`Error`, `Terminal`, ...).
	pub Name:&'static str,

	/// The record schema id the family writes.
	pub Schema:&'static str,

	/// The table the rows live in.
	pub Table:TableDefinition<'static, &'static str, &'static [u8]>,

	/// The crate path the family belongs to (`Substrate/Store::Error`).
	pub Subject:&'static str,

	/// The tables this family's check reads.
	pub Reads:&'static [&'static str],

	/// What the family's consistent check asserts.
	pub Message:&'static str,

	/// The projection stem the family renders under (`Errors`).
	pub Title:&'static str,

	/// The projection name the family writes metadata under (`errors`), when
	/// declared.
	pub Projection:Option<&'static str>,

	/// `Public` (exposed to consumers and `Generated/`) or `Internal`
	/// (server-side only: keys, reductions, receipts, steps, plans).
	pub Visibility:&'static str,

	/// `true` for an event table: rows are visible inside the writing
	/// transaction (hooks and reducers see them) and cleared before commit.
	pub Event:bool,

	/// The field names in declaration order.
	pub Field:&'static [&'static str],

	/// The check id (`Error_Consistent`).
	pub Check:&'static str,

	/// Number of rows the family currently holds.
	pub Count:fn(&Path) -> Result<usize, String>,

	/// The keys the family contributes to `Key::Collect`.
	pub Ids:fn(&Path) -> Result<Vec<String>, String>,

	/// How the family contributes to `Key::Collect` (`Full` by default).
	pub Key_Mode:Key_Mode,

	/// The rows as JSON values, for the generic `Model::Family` renderer.
	pub Rows:fn(&Path) -> Result<Vec<serde_json::Value>, String>,

	/// One row formatted as `Family key field=value ...`, for `Eval`.
	pub Eval:fn(&Path, &str) -> Result<Option<String>, String>,

	/// Every row that fails validation, as `(subject, reason)`.
	pub Consistent:fn(&Path) -> Result<Vec<(String, String)>, String>,
}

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

	let Digest = crate::Model::Digest_Of(&Writes.join("\n"));

	let mut Table = S!(Try(Write.open_table(crate::Table::Commitlog)))?;

	let mut Seq:u64 = 1;

	if let Some((Last, _)) = S!(Try(Table.last()))? {
		if let Ok(Prev) = Last.value().parse::<u64>() {
			Seq = Prev + 1;
		}
	}

	let Row = crate::Commitlog::Type {
		Seq,

		Digest,

		Writes,

		Reducer:Some(crate::Reducer::Active()),

		Outcome:Some(String::from("Ok")),
	};

	let Bytes = S!(Try(serde_json::to_vec(&Row)))?;

	S!(Try(Table.insert(Row.Key().as_str(), Bytes.as_slice())))?;

	// The commitlog is written straight into its table (it cannot call
	// `Write_Rows` from inside the commit path), so record its metadata and
	// canonical digest here, in the same transaction. The table iterates in
	// key order already, so the digest is computed in one streaming pass
	// instead of copying every row into memory.
	let mut Hasher = {
		use sha2::Digest as _;

		sha2::Sha256::new()
	};

	for Each in S!(Try(Table.iter()))? {
		let (Key, Value) = S!(Try(Each))?;

		Hasher.update(Key.value().as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Value.value());

		Hasher.update([b'\n']);
	}

	let Table_Digest = {
		use sha2::Digest as _;

		crate::Model::Hex(&Hasher.finalize())
	};

	let mut Meta = S!(Try(Write.open_table(crate::Table::Metadata)))?;

	let Schema_Row = serde_json::json!({
		"Schema": crate::Commitlog::SCHEMA,
		"Scope": "global"
	});

	let Schema_Bytes = S!(Try(serde_json::to_vec(&Schema_Row)))?;

	S!(Try(Meta.insert(
		crate::Table::Metadata_For("commitlog").as_str(),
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

	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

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

	crate::Family::Txn(Store, || {
		let Removed_Raw =
			Write_Active(At, Rows, &Key, Projection, Append, Scope)?;

		// A key removed and re-inserted in the same write is an update, not a
		// delete: the net removed set excludes the keys the write adds.
		let Removed:Vec<String> = Removed_Raw
			.into_iter()
			.filter(|One| !Seen.contains(One))
			.collect();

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
fn Write_Active<T:Serialize>(
	At:TableDefinition<'static, &'static str, &'static [u8]>,

	Rows:&[T],

	Key:&impl Fn(&T) -> String,

	Projection:Option<(&'static str, &'static str)>,

	Append:bool,

	Scope:Option<fn(&T) -> String>,
) -> Result<Vec<String>, String> {
	Active.with(|Cell| {
		let Borrow = Cell.borrow();

		let Write = Borrow
			.as_ref()
			.ok_or_else(|| String::from("write outside a transaction"))?;

		let mut Table = S!(Try(Write.open_table(At)))?;

		let Range = S!(Try(Table.iter()))?;

		let Keys:Vec<String> = S!(
			Range
				|> Filtered_Map(|Each| {
					Each.ok().map(|(Key, _)| Key.value().to_string())
				})
				|> Collect
		);

		let mut Removed:Vec<String> = Vec::new();

		if !Append {
			// `Scope` names a field whose value is the key's first segment:
			// only rows owned by the incoming rows' scopes are replaced, the
			// other scopes in the same table survive.
			let Owners:Option<bbtree::unsync::BBTreeSet<String>> = Scope
				.map(|Scope| Rows.iter().map(|Each| Scope(Each)).collect());

			for One in Keys {
				if let Some(Owners) = &Owners {
					let First = One.split('/').next().unwrap_or("");

					if !Owners.contains(First) {
						continue;
					}
				}

				S!(Try(Table.remove(One.as_str())))?;

				Removed.push(One);
			}
		}

		// Serialize each row once: the bytes go to the table and, for a
		// replacing write, straight into the digest input.
		let mut Encoded:Vec<(String, Vec<u8>)> = Vec::with_capacity(Rows.len());

		for Each in Rows {
			let Row_Key = Key(Each);

			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			S!(Try(Table.insert(Row_Key.as_str(), Bytes.as_slice())))?;

			Encoded.push((Row_Key, Bytes));
		}

		if let Some((Projection_Name, Schema)) = Projection {
			let Metadata =
				serde_json::json!({ "Schema": Schema, "Scope": "global" });

			let Bytes = S!(Try(serde_json::to_vec(&Metadata)))?;

			let mut Meta = S!(Try(Write.open_table(crate::Table::Metadata)))?;

			S!(Try(Meta.insert(
				crate::Table::Metadata_For(Projection_Name).as_str(),
				Bytes.as_slice(),
			)))?;

			// The family's canonical digest: SHA-256 over the table's rows
			// sorted by key, each as `key \0 json \n`. An appending or
			// scoped write hashes the open table in one streaming pass; a
			// replacing write hashes the rows it already serialized.
			let Digest = if Append || Scope.is_some() {
				use sha2::Digest as _;

				let mut Hasher = sha2::Sha256::new();

				for Each in S!(Try(Table.iter()))? {
					let (RowKey, Value) = S!(Try(Each))?;

					Hasher.update(RowKey.value().as_bytes());

					Hasher.update([0u8]);

					Hasher.update(Value.value());

					Hasher.update([b'\n']);
				}

				crate::Model::Hex(&Hasher.finalize())
			} else {
				Encoded.sort_by(|A, B| A.0.cmp(&B.0));

				Digest_Rows(Encoded)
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
		let Inner = crate::Open::Read(Store)?;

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
		let Inner = crate::Open::Read(Store)?;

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

			let Table = S!(Try(Write.open_table(crate::Table::Metadata)))?;

			let Value =
				Table.get(Key).map_err(|Problem| format!("{Problem}"))?;

			Ok(Value.map(|Each| Each.value().to_vec()))
		});
	}

	if !Store.is_file() {
		return Ok(None);
	}

	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(crate::Table::Metadata) else {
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

			let mut Table = S!(Try(Write.open_table(crate::Table::Metadata)))?;

			S!(Try(Table.insert(Key, Bytes.as_slice())))?;

			Ok(())
		});
	}

	let Db = crate::Open::Write(Store)?;

	let Write = S!(Try(Db.begin_write()))?;

	{
		let mut Table = S!(Try(Write.open_table(crate::Table::Metadata)))?;

		S!(Try(Table.insert(Key, Bytes.as_slice())))?;
	}

	S!(Try(Write.commit()))?;

	Ok(())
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

	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Ok(Table) = Read.open_table(At) else {
		return Ok(false);
	};

	let Found =
		Table.get(Key).map_err(|Problem| format!("{Problem}"))?.is_some();

	Ok(Found)
}

/// The families exposed to consumers and `Generated/` (`Visibility: Public`).
pub fn Public() -> Vec<Descriptor> {
	All().into_iter().filter(|Each| Each.Visibility == "Public").collect()
}

/// The server-side-only families (`Visibility: Internal`).
pub fn Internal() -> Vec<Descriptor> {
	All().into_iter().filter(|Each| Each.Visibility == "Internal").collect()
}

/// The registry of declared families. A new family is one `Family!`
/// declaration and one line here.
pub fn All() -> Vec<Descriptor> {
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
		crate::HostEntry::Descriptor(),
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
		crate::HostContract::Descriptor(),
		crate::HostProvider::Descriptor(),
		crate::HostOverride::Descriptor(),
		crate::HostSubstitution::Descriptor(),
		crate::Provider::Descriptor(),
		crate::Transition::Descriptor(),
		crate::ControlFlow::Descriptor(),
		crate::FlowProjection::Descriptor(),
		crate::S2Cell::Descriptor(),
		crate::S2Shape::Descriptor(),
		crate::S2Invocation::Descriptor(),
		crate::S2Sequence::Descriptor(),
		crate::S2Flow::Descriptor(),
		crate::S2Link::Descriptor(),
		crate::HostTemplate::Descriptor(),
		crate::S2Policy::Descriptor(),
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

				$crate::Table::$Table,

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

				$crate::Table::$Table,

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

			Id:&str,
		) -> Result<Option<String>, String> {
			for Each in Read(Store)? {
				if Each.Key() == Id {
					let Value = S!(Try(serde_json::to_value(&Each)))?;

					let mut Out =
						format!("{} {}", stringify!($Name), Each.Key());

					for Field in &[$( stringify!($Field) ),*] {
						let Text = match Value.get(*Field) {
							Some(serde_json::Value::String(Text)) => {
								Text.clone()
							},

							Some(serde_json::Value::Array(Items)) => Items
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

						Out.push_str(&format!(
							" {}={}",

							Field.to_lowercase(),

							Text
						));
					}

					return Ok(Some(Out));
				}
			}

			Ok(None)
		}

		pub fn Descriptor() -> $crate::Family::Descriptor {
			$crate::Family::Descriptor {
				Name: stringify!($Name),

				Schema: SCHEMA,

				Table: $crate::Table::$Table,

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

				Ids: |Store: &std::path::Path| {
					Read(Store).map(|Rows| Rows.into_iter().map(|Each| Each.Key()).collect())
				},

				Key_Mode: {
					#[allow(unused_mut, unused_assignments)]
					let mut Mode = $crate::Family::Key_Mode::Full;

					$( Mode = $crate::Family::Key_Mode::$Keys; )?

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

/// Filter rows by a predicate and sort by a projected key: the shared body of
/// every `For_*` / `Reading` helper.
pub fn Select<T, K:Ord>(
	Rows:Vec<T>,

	Predicate:impl Fn(&T) -> bool,

	Key:impl Fn(&T) -> K,
) -> Vec<T> {
	let mut Out:Vec<T> =
		Rows.into_iter().filter(|Each| Predicate(Each)).collect();

	Sort_By(&mut Out, Key);

	Out
}

/// Sort rows in place by a projected key: the shared tail of every `For_*`
/// / `Reading` helper.
pub fn Sort_By<T, K:Ord>(Rows:&mut [T], Key:impl Fn(&T) -> K) {
	Rows.sort_by(|A, B| Key(A).cmp(&Key(B)));
}

/// SHA-256 over `(key, bytes)` pairs sorted by key: the family's canonical
/// digest.
pub fn Digest_Rows(mut Rows:Vec<(String, Vec<u8>)>) -> String {
	use sha2::Digest as _;

	Rows.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Hasher = sha2::Sha256::new();

	for (Key, Bytes) in &Rows {
		Hasher.update(Key.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes);

		Hasher.update([b'\n']);
	}

	crate::Model::Hex(&Hasher.finalize())
}

/// The canonical digest of one family's stored table (empty when the family
/// has no rows or no such family exists).
pub fn Table_Digest(Store:&Path, Name:&str) -> Result<String, String> {
	let Families = All();

	let One = S!(Let_Some(Families.iter().find(|Each| Each.Name == Name), One, {
		return Err(format!("unknown family '{Name}'"));
	}));

	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Table = Connective::Recover! {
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
	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Meta = Connective::Recover! {
		Result: Read.open_table(crate::Table::Metadata),

		Miss: return Ok(None),
	};

	let Key = format!("Metadata/{Name}/digest");

	let Found:Option<Vec<u8>> = match S!(Try(Meta.get(Key.as_str())))? {
		Some(Value) => Some(Value.value().to_vec()),

		None => None,
	};

	match Found {
		Some(Bytes) => {
			let Json:serde_json::Value =
				S!(Try(serde_json::from_slice(&Bytes)))?;

			Ok(S!(Json.get("Digest") |> Texted |> Map(|Each| Each.to_string())))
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
		let Projection = S!(Let_Some(One.Projection, Projection, { continue; }));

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

	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Meta = S!(Try(Write.open_table(crate::Table::Metadata)))?;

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
