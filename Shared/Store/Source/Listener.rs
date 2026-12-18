//! # Store::Listener: a subscription query and its per-commit delta batches
//!
//! ## What this is
//!
//! `Listener` rows: `{ Id, Table, Where, View }` - one declared subscription
//! query: the table it watches, an optional predicate (`Where`, empty means
//! all rows) and the view/output it feeds. `For_Table(Store, Table)` returns
//! the listeners on one table; `Batch(Store, After)` maps the commitlog feed
//! (`Stream::Since`) to one `Update` per committed transaction: `{ Seq,
//! Reducer, Listeners }` - at most one update per commit, naming every
//! listener whose table the transaction wrote. A transaction that touches no
//! watched table yields no update.
//!
//! ## Why it exists
//!
//! `Fanout` answers "which views/hooks react" and `Stream` walks commits; a
//! subscriber needs the bundle per commit and the query rows that say what it
//! watches. `Listener` is the query row and `Batch` is the 0-or-1 update per
//! commit guarantee, resumable by `Seq`.
//!
//! ## What it refuses
//!
//! - A listener without an id or a table: refused at write.
//! - Nothing in `Batch`: an unwatched table produces no update.

Family! {

	Listener,

	Schema: "Land.Knowledge.Listener/dev",

	Table: Listener,

	Title: "Listeners",

	Projection: "listeners",

	Keys: Summary,

	Fields {
		/// The listener id.
		Id: String,

		/// The table the listener watches.
		Table: String,

		/// Optional predicate (`Field=Value && ...`); empty watches all rows.
		Where: String,

		/// The view/output the listener feeds.
		View: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Table.is_empty() {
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

/// The listeners on one table, ordered by `Id`.
pub fn For_Table(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Each.Table == Table).collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}

/// The rows a listener's query matches: the watched table's rows as JSON,
/// filtered by `Where` (`Filter::Allows`) when non-empty. A listener whose
/// table is not a family is refused by name.
pub fn Rows(
	Store:&std::path::Path,

	Id:&str,
) -> Result<Vec<serde_json::Value>, String> {
	let One = Read(Store)?
		.into_iter()
		.find(|Each| Each.Id == Id)
		.ok_or_else(|| format!("unknown listener `{Id}`"))?;

	let Family = crate::Family::All()
		.into_iter()
		.find(|Each| Each.Name == One.Table)
		.ok_or_else(|| {
			format!(
				"listener `{Id}` watches `{}`, which no family owns",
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

/// The updates committed after `After`: one `Update` per commit that wrote a
/// watched table, naming every listener whose table changed (deduped,
/// sorted). Commits that touch no watched table yield no update.
pub fn Batch(Store:&std::path::Path, After:u64) -> Result<Vec<Update>, String> {
	let Listeners = Read(Store)?;

	let mut Out:Vec<Update> = Vec::new();

	for Step in crate::Stream::Since(Store, After)? {
		let mut Hit:Vec<String> = Vec::new();

		for Each in &Listeners {
			if Step.Tables.iter().any(|Table| *Table == Each.Table)
				&& !Hit.contains(&Each.Id)
			{
				Hit.push(Each.Id.clone());
			}
		}

		if Hit.is_empty() {
			continue;
		}

		Hit.sort();

		Out.push(Update { Seq:Step.Seq, Reducer:Step.Reducer, Listeners:Hit });
	}

	Ok(Out)
}
