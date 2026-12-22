//! # LibraryStore::Listener: a subscription query and its per-commit delta batches
//!
//! ## Contract
//!
//! - `Listener` rows `{ ID, Table, Where, View }` MUST declare one
//!   subscription; `Where` empty means all rows.
//! - `For_Table(Store, Table)` MUST return listeners on one table;
//!   `Batch(Store, After)` MUST map `Stream::Since` to at most one `Update` per
//!   committed transaction, naming every matching listener, resumable by `Seq`.
//! - A listener without id or table MUST be refused at write; an unwatched
//!   table MUST produce no update.
//!
//! ## Limits
//!
//! - `Fanout` answers which views/hooks react; `Stream` walks commits; this
//!   owns query rows and batch guarantee.
//! - No second subscription store.

Family! {

	Listener,

	Schema: "Land.Knowledge.Listener/dev",

	Table: Listener,

	Title: "Listeners",

	Projection: "listeners",

	Key_Mode: Summary,

	Field {
		/// The listener id.
		ID: String,

		/// The table the listener watches.
		Table: String,

		/// Optional predicate (`Field=Value && ...`); empty watches all rows.
		Where: String,

		/// The view/output the listener feeds.
		View: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Table.is_empty() {
			return Err(String::from("a listener needs an id and a table"));
		}

		Ok(())
	},

	Message: "every listener names its id, table, predicate and view",
}

/// One committed transaction's bundled update: at most one per commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {

	pub Seq:u64,

	pub Reducer:String,

	pub Listeners:Vec<String>,
}

/// The listeners on one table, ordered by `ID`.
pub fn For_Table(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {

	Ok(crate::Family::Select(
		Read(Store)?,

		|Each| Each.Table == Table,

		|Each| Each.ID.clone(),
	))
}

/// The rows a listener's query matches: the watched table's rows as JSON,
/// filtered by `Where` (`Filter::Allows`) when non-empty. A listener whose
/// table is not a family is refused by name.
pub fn Rows(
	Store:&std::path::Path,

	ID:&str,
) -> Result<Vec<serde_json::Value>, String> {

	let One = Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("unknown listener `{ID}`"))?;

	let Family = crate::Family::All()
		.into_iter()
		.find(|Each| Each.Name == One.Table)
		.ok_or_else(|| {
			format!(
				"listener `{ID}` watches `{}`, which no family owns",

				One.Table
			)
		})?;

	let Rows = (Family.Rows)(Store)?;

	let mut Out:Vec<serde_json::Value> = Vec::new();

	for Row in Rows {
		if !One.Where.is_empty() && !crate::Filter::Allows(&One.Where, &Row) {
			continue;
		}

		// Row-level security: a filter on the watched table hides rows the
		// query would otherwise return.
		if !crate::Filter::Permits(Store, &One.Table, &Row)? {
			continue;
		}

		Out.push(Row);
	}

	Ok(Out)
}

/// One listener's row delta for one committed transaction: the keys added and
/// removed in the watched table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delta {

	pub Seq:u64,

	pub Listener:String,

	pub Inserts:Vec<String>,

	pub Deletes:Vec<String>,
}

/// The row deltas committed after `After`: for every commit and every
/// listener whose table changed, the keys the transaction added and removed
/// (`Fanout::Changes_Of`). A listener's own `Where` predicate is not applied
/// (keys carry no row values); `Rows` evaluates the query.
pub fn Deltas(Store:&std::path::Path, After:u64) -> Result<Vec<Delta>, String> {

	let Listeners = Read(Store)?;

	let mut Out:Vec<Delta> = Vec::new();

	for Row in crate::Commitlog::Read(Store)? {
		if Row.Seq <= After {
			continue;
		}

		let Changes = crate::Fanout::Changes_Of(&Row.Writes);

		for Each in &Listeners {
			let mut Inserts:Vec<String> = Vec::new();

			let mut Deletes:Vec<String> = Vec::new();

			for Change in &Changes {
				if Change.Table != Each.Table {
					continue;
				}

				Inserts.extend(Change.Added.iter().cloned());

				Deletes.extend(Change.Removed.iter().cloned());
			}

			if Inserts.is_empty() && Deletes.is_empty() {
				continue;
			}

			Inserts.sort();

			Deletes.sort();

			Out.push(Delta {
				Deletes,
				Inserts,
				Listener:Each.ID.clone(),
				Seq:Row.Seq,
			});
		}
	}

	Out.sort_by(|A, B| {
		(A.Seq, A.Listener.as_str()).cmp(&(B.Seq, B.Listener.as_str()))
	});

	Ok(Out)
}

/// Fold `View` rows into listeners: one listener per view (`ID`
/// `View/<view.ID>`, `Table` its first read, `Where` empty, `View` its
/// output). Existing listeners win; sorted by `ID`.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let mut Out:Vec<Type> = Read(Store)?;

	for Each in crate::View::Read(Store)? {
		let Table = S!(Let_Some(Each.Reads.first(), Table, {
			continue;
		}));

		let ID = format!("View/{}", Each.ID);

		if Out.iter().any(|One| One.ID == ID) {
			continue;
		}

		Out.push(Type {
			ID,
			Table:Table.clone(),
			View:Each.Output.clone(),
			Where:String::new(),
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

/// The updates committed after `After`: one `Update` per commit that wrote a
/// watched table, naming every listener whose table changed (deduped,
/// sorted). Commits that touch no watched table yield no update.
pub fn Batch(Store:&std::path::Path, After:u64) -> Result<Vec<Update>, String> {

	let Listeners = Read(Store)?;

	let mut Out:Vec<Update> = Vec::new();

	for Step in crate::Stream::Since(Store, After)? {
		let mut Hit:Vec<String> = Vec::new();

		for Each in &Listeners {
			if Step.Table.iter().any(|Table| *Table == Each.Table)

				&& !Hit.contains(&Each.ID)

			{
				Hit.push(Each.ID.clone());
			}
		}

		if Hit.is_empty() {
			continue;
		}

		Hit.sort();

		Out.push(Update { Listeners:Hit, Reducer:Step.Reducer, Seq:Step.Seq });
	}

	Ok(Out)
}
