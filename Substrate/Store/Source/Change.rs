//! # LibraryStore::Change: provenance for edits to the code that builds the code
//!
//! ## Contract
//!
//! - `Change` rows MUST record one landed edit: path, before/after digests,
//!   owner predicate, and verifying gate, upserted by `Path@After`.
//! - A change without a path or after digest MUST be refused.
//! - The journal MUST record only what the owner requested, never anything
//!   about a person.
//!
//! ## Limits
//!
//! - The journal grows with every edit and never rewrites an earlier row.
//! - Generated files carry a provenance banner; hand-written Rust carries a
//!   `Change` row.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableTable;

use Tabular::Table;

Family! {

	Change,

	Schema: "Land.Knowledge.Change/dev",

	Table: Change,

	Title: "Changes",

	Projection: "changes",

	Append: true,

	Field {
		/// The path relative to the Land root (e.g.
		/// `Substrate/Store/Source/Library.rs`).
		Path: String,

		/// The digest of the file before the edit, or `unrecorded`/`absent`.
		Before: String,

		/// The digest of the file after the edit.
		After: String,

		/// What the owner requested: the predicate (goal/requirement/decision).
		#[serde(alias = "Reason")]
		Predicate: String,

		/// The gate that verified the edit (test name or command).
		Gate: String,

		/// `landed` | `unverified` | `reverted`.
		Verdict: String,

		/// When the edit landed (ISO-8601 date or datetime).
		At: String,
	},

	Key: |Each: &Type| format!("{}@{}", Each.Path, Each.After),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Path.is_empty() || Each.After.is_empty() {
			return Err(String::from(
				"a change needs a path and an after digest",
			));
		}

		Ok(())
	},

	Message: "every change names its path, before/after digests, predicate and gate",
}

/// Record one edit with the after digest computed from the file at `Root/Path`.
///
/// The reusable helper: any crate or Element in the monorepo calls this after
/// an edit (or its build step does), so the change journal needs no separate
/// digest tool.
pub fn Landed(
	Store:&Path,

	Root:&Path,

	Path:&str,

	Before:&str,

	Predicate:&str,

	Gate:&str,

	Verdict:&str,

	At:&str,
) -> Result<usize, String> {

	let At_Path = Root.join(Path);

	let Text =
		S!(Context(std::fs::read_to_string(&At_Path), At_Path.display()))?;

	let After = Projective::File::Digest_Of(&Text);

	Write(
		Store,

		&[Type {
			After,

			At:At.to_string(),

			Before:Before.to_string(),

			Gate:Gate.to_string(),

			Path:Path.to_string(),

			Predicate:Predicate.to_string(),

			Verdict:Verdict.to_string(),
		}],
	)
}

/// Rewrite every stored row in the current shape (drops legacy fields from the
/// stored JSON; the key stays `Path@After`).
pub fn Normalise(Store:&Path) -> Result<usize, String> {

	let Row = Read(Store)?;

	let Inner = Tabular::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut At = S!(Try(Write.open_table(Table::Change)))?;

		let Keys:Vec<String> = S!(Keyed(At))?;

		for Key in Keys {
			S!(Try(At.remove(Key.as_str())))?;
		}

		for One in &Row {
			let Bytes = S!(Try(serde_json::to_vec(One)))?;

			S!(Try(At.insert(One.Key().as_str(), Bytes.as_slice())))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Row.len())
}
