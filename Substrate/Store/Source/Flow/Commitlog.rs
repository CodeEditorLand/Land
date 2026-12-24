//! # LibraryStore::Flow::Commitlog: one append-only record per committed transaction
//!
//! ## Contract
//!
//! - `Commitlog` rows `{ Seq, Digest, Writes }` MUST be written in the same
//!   transaction as each committed `Family::Txn`, with gapless `Seq` from 1,
//!   `Digest` over `Name:Count` write set, `Writes` that set, `Append: true`,
//!   key `{:010}`, `Visibility: Internal`.
//! - `Seq == 0` or an empty `Digest` MUST be refused at write.
//!
//! ## Limits
//!
//! - Semantic log on top of redb's WAL: which logical transaction committed,
//!   what it wrote, its digest.
//! - A rolled-back transaction leaves no row.
//! - A rewrite of an existing sequence: `Append: true` plus the key makes the
//!   log monotonic; a commit reads the highest key and appends the next.

Family! {

	Commitlog,

	Schema: "Land.Knowledge.Commitlog/dev",

	Table: Tabular::Storage::Table::Foundation::Store::Commitlog::Const,

	Title: "Commitlog",

	Projection: "commitlog",

	Visibility: Internal,

	Key_Mode: None,

	Append: true,

	Field {
		/// The gapless transaction sequence (1-based).
		Seq: u64,

		/// SHA-256 over the write set.
		Digest: String,

		/// The write set: `Family:Count` per `Write_Rows` call.
		Writes: Vec<String>,

		/// The outermost reducer that ran the transaction (absent on rows
		/// written before the field existed).
		Reducer: Option<String>,

		/// The transaction outcome (`Ok` for every committed row; absent on
		/// older rows).
		Outcome: Option<String>,
	},

	Key: |Each: &Type| format!("{:010}", Each.Seq),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Seq == 0 {
			return Err(String::from("a commitlog entry needs a positive Seq"));
		}

		if Each.Digest.is_empty() {
			return Err(String::from("a commitlog entry needs a Digest"));
		}

		Ok(())
	},

	Message: "every commitlog row names its sequence, digest and write set",
}
