//! # Store::Commitlog: one append-only record per committed transaction
//!
//! ## What this is
//!
//! `Commitlog` rows: `{ Seq, Digest, Writes }` - one row per committed
//! `Family::Txn`, written inside the same transaction just before commit.
//! `Seq` is the gapless sequence number (1, 2, 3, ...), `Digest` is SHA-256
//! over the transaction's write set (`Name:Count` per `Write_Rows` call,
//! newline-joined), and `Writes` is that write set. `Append: true`, key
//! `{:010}` of `Seq`, `Visibility: Internal`.
//!
//! ## Why it exists
//!
//! A commitlog is the durable record of committed transactions (replay,
//! replication, history). redb already writes its own WAL; this family is the
//! *semantic* log on top: which logical transaction committed, what it wrote,
//! and its digest, so a reader can walk history or verify a replay without
//! decoding redb pages. A rolled-back transaction leaves no row.
//!
//! ## What it refuses
//!
//! - `Seq == 0` or an empty `Digest`: refused at write.
//! - A rewrite of an existing sequence: `Append: true` plus the key makes the
//!   log monotonic; a commit reads the highest key and appends the next.

Family! {

	Commitlog,

	Schema: "Land.Knowledge.Commitlog/dev",

	Table: Commitlog,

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
