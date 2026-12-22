//! # LibraryStore::View: read-only derived declarations
//!
//! ## Contract
//!
//! - `View` rows `{ ID, Element, Reads, Output, Derivation, Anonymous, Key }`
//!   MUST record one read-only view; a view declares no writes.
//! - `For_Element(Store, Element)` MUST return views ordered by `ID`;
//!   `Refresh(Store, ID)` MUST recompute read-table and combined digests and
//!   refuse a read naming a table no family owns; `Refresh_For(Store, Table)`
//!   MUST refresh every view reading that table.
//! - A view without id, element, reads or output MUST be refused at write.
//!
//! ## Limits
//!
//! - `Transform` stays the reusable pure function; `View` declares reads and
//!   writes nothing.
//! - `Generated/Views.rs` materialises the registry; no second view list.

Family! {

	View,

	Schema: "Land.Knowledge.View/dev",

	Table: View,

	Title: "Views",

	Projection: "views",

	Key_Mode: Summary,

	Field {
		/// The view id (`Element/Name`).
		ID: String,

		/// The Element that owns the view.
		Element: String,

		/// The tables the view reads.
		Reads: Vec<String>,

		/// The output: a projection name, a `Generated` table, or a result name.
		Output: String,

		/// Where the view came from (`LibraryStore::Model`, `Rest`, `Maintain`).
		Derivation: String,

		/// `true` when the view is shared (no per-caller context).
		Anonymous: bool,

		/// The view's primary key column/field, empty when none.
		Key: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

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

/// One view's derived state: the digest of each declared read table and a
/// combined digest over them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {

	pub ID:String,

	pub Reads:Vec<(String, String)>,

	pub Digest:String,
}

/// Recompute one view's snapshot from its declared `Reads` only; a read that
/// names a table no family owns is refused by name.
pub fn Refresh(Store:&std::path::Path, ID:&str) -> Result<Snapshot, String> {

	let View = Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("unknown view `{ID}`"))?;

	Snapshot_Of(Store, &View)
}

/// Recompute every view reading one of `Table` (the changed tables of a
/// commit, e.g. `Fanout::Plan`), each view once, ordered by `ID`.
pub fn Refresh_For(
	Store:&std::path::Path,

	Table:&[String],
) -> Result<Vec<Snapshot>, String> {

	let mut Out:Vec<Snapshot> = Vec::new();

	for One in Table {
		for Each in Reading(Store, One)? {
			if Out.iter().any(|Seen| Seen.ID == Each.ID) {
				continue;
			}

			Out.push(Snapshot_Of(Store, &Each)?);
		}
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

fn Snapshot_Of(Store:&std::path::Path, Each:&Type) -> Result<Snapshot, String> {

	let Known:Vec<&str> =
		crate::Family::All().iter().map(|One| One.Name).collect();

	let mut Reads:Vec<(String, String)> = Vec::new();

	for Table in &Each.Reads {
		S!(Guard(
			Known.iter().any(|Name| *Name == Table.as_str()),

			format!("view `{}` reads `{Table}`, which no family owns", Each.ID)
		));

		let Digest = crate::Family::Table_Digest(Store, Table)?;

		Reads.push((Table.clone(), Digest));
	}

	let Joined = Reads
		.iter()
		.map(|(Table, Digest)| format!("{Table}:{Digest}"))
		.collect::<Vec<String>>()
		.join("\n");

	Ok(Snapshot {
		Digest:Projective::File::Digest_Of(&Joined),
		ID:Each.ID.clone(),
		Reads,
	})
}

/// Fold the public families' projections into `View` rows: one view per
/// family that declares a `Projection` - `ID` `Store/<Title>`, `Element`
/// `Store`, `Reads` `[Family]`, `Output` `<Title>.md`, `Derivation`
/// `LibraryStore::Model`, shared (`Anonymous: true`). Sorted by `ID`.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let _ = Store;

	let mut Out:Vec<Type> = Vec::new();

	for Each in crate::Family::Public() {
		if Each.Projection.is_none() {
			continue;
		}

		Out.push(Type {
			Anonymous:true,
			Derivation:String::from("Store::Model"),
			Element:String::from("Store"),
			ID:format!("Store/{}", Each.Title),
			Key:String::new(),
			Output:format!("{}.md", Each.Title),
			Reads:vec![Each.Name.to_string()],
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

/// One Element's views, ordered by `ID`.
pub fn For_Element(
	Store:&std::path::Path,

	Element:&str,
) -> Result<Vec<Type>, String> {

	Ok(crate::Family::Select(
		Read(Store)?,

		|Each| Each.Element == Element,

		|Each| Each.ID.clone(),
	))
}

/// The views that read one table, ordered by `ID`: the set an incremental
/// refresh recomputes when that table changes (a transaction's write-set maps
/// to the views reading those tables).
pub fn Reading(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {

	Ok(crate::Family::Select(
		Read(Store)?,

		|Each| Each.Reads.iter().any(|Read| Read == Table),

		|Each| Each.ID.clone(),
	))
}
