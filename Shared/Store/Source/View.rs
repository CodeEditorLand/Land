//! # Store::View: read-only derived declarations
//!
//! ## What this is
//!
//! `View` rows: `{ Id, Element, Reads, Output, Derivation }` - one record per
//! read-only view: which tables it reads, what it outputs (a projection, a
//! `Generated` table, or a named result) and where it came from. A view
//! declares no writes. `For_Element(Store, Element)` returns one Element's
//! views ordered by `Id`.
//!
//! ## Why it exists
//!
//! A read-only derived function computed from tables, subscribable and
//! incrementally refreshed, was implicit: a projection rendered from tables, a
//! `Generated/` table materialised from rows, a `Transform` that only reads.
//! As rows, views are facts: a consumer can list what is derived and from
//! what, `Generated/Views.rs` materialises the view registry for the binary,
//! and a `Subscription` can name a view as its output. `Transform` stays the
//! reusable pure function; `View` is the declaration that reads tables and
//! writes nothing.
//!
//! ## What it refuses
//!
//! - A view without id, element, reads or output: refused at write (a view with
//!   no reads derives nothing; a view with no output is invisible).

Family! {

	View,

	Schema: "Land.Knowledge.View/dev",

	Table: View,

	Title: "Views",

	Projection: "views",

	Keys: Summary,

	Fields {
		/// The view id (`Element/Name`).
		Id: String,

		/// The Element that owns the view.
		Element: String,

		/// The tables the view reads.
		Reads: Vec<String>,

		/// The output: a projection name, a `Generated` table, or a result name.
		Output: String,

		/// Where the view came from (`Store::Model`, `Rest`, `Maintain`).
		Derivation: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Element.is_empty()

			|| Each.Reads.is_empty()

			|| Each.Output.is_empty()

		{
			return Err(String::from(
				"a view needs an id, an element, at least one read and an output",
			));
		}

		Ok(())
	},

	Message: "every view names its id, element, reads, output and derivation",
}

/// One Element's views, ordered by `Id`.
pub fn For_Element(
	Store:&std::path::Path,

	Element:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Element == Element)
		.collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}

/// The views that read one table, ordered by `Id`: the set an incremental
/// refresh recomputes when that table changes (a transaction's write-set maps
/// to the views reading those tables).
pub fn Reading(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Reads.iter().any(|Read| Read == Table))
		.collect();

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Ok(Out)
}
