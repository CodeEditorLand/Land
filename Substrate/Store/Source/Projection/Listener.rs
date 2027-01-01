//! # LibraryStore::Projection::Listener: a subscription query and its per-commit delta batches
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

	Table: Tabular::Storage::Table::Model::Schema::Listener::Const,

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
	pub Seq: u64,

	pub Reducer: String,

	pub Listeners: Vec<String>,
}

#[path = "Listener/For_Table.rs"]
pub mod For_Table;

#[path = "Listener/Rows.rs"]
pub mod Rows;

#[path = "Listener/Deltas.rs"]
pub mod Deltas;

#[path = "Listener/Derive.rs"]
pub mod Derive;

#[path = "Listener/Batch.rs"]
pub mod Batch;

#[path = "Listener/Delta.rs"]
pub mod Delta;
