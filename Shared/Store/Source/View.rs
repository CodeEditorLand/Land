//! # Store::View: read-only derived declarations
//!
//! ## What this is
//!
//! `View` rows: `{ Id, Element, Reads, Output, Derivation, Anonymous, Key }` -
//! one record per read-only view: which tables it reads, what it outputs (a
//! projection, a `Generated` table, or a named result), where it came from,
//! whether it is shared/anonymous (`Anonymous`, no per-caller context) and
//! its optional primary key. A view declares no writes. `For_Element(Store,
//! Element)` returns one Element's views ordered by `Id`; `Refresh(Store, Id)`
//! recomputes a view's snapshot (the digest of each declared read table and a
//! combined digest) and refuses a read naming a table no family owns;
//! `Refresh_For(Store, Tables)` refreshes every view reading one of the
//! changed tables (`Fanout::Plan` output).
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

		/// `true` when the view is shared (no per-caller context).
		Anonymous: bool,

		/// The view's primary key column/field, empty when none.
		Key: String,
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

/// One view's derived state: the digest of each declared read table and a
/// combined digest over them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	pub Id:String,

	pub Reads:Vec<(String, String)>,

	pub Digest:String,
}

/// Recompute one view's snapshot from its declared `Reads` only; a read that
/// names a table no family owns is refused by name.
pub fn Refresh(Store:&std::path::Path, Id:&str) -> Result<Snapshot, String> {
	let View = Read(Store)?
		.into_iter()
		.find(|Each| Each.Id == Id)
		.ok_or_else(|| format!("unknown view `{Id}`"))?;

	Snapshot_Of(Store, &View)
}

/// Recompute every view reading one of `Tables` (the changed tables of a
/// commit, e.g. `Fanout::Plan`), each view once, ordered by `Id`.
pub fn Refresh_For(
	Store:&std::path::Path,

	Tables:&[String],
) -> Result<Vec<Snapshot>, String> {
	let mut Out:Vec<Snapshot> = Vec::new();

	for Table in Tables {
		for Each in Reading(Store, Table)? {
			if Out.iter().any(|Seen| Seen.Id == Each.Id) {
				continue;
			}

			Out.push(Snapshot_Of(Store, &Each)?);
		}
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
}

fn Snapshot_Of(Store:&std::path::Path, Each:&Type) -> Result<Snapshot, String> {
	let Known:Vec<&str> =
		crate::Family::All().iter().map(|One| One.Name).collect();

	let mut Reads:Vec<(String, String)> = Vec::new();

	for Table in &Each.Reads {
		if !Known.iter().any(|Name| *Name == Table.as_str()) {
			return Err(format!(
				"view `{}` reads `{Table}`, which no family owns",
				Each.Id
			));
		}

		let Digest = crate::Family::Table_Digest(Store, Table)?;

		Reads.push((Table.clone(), Digest));
	}

	let Joined = Reads
		.iter()
		.map(|(Table, Digest)| format!("{Table}:{Digest}"))
		.collect::<Vec<String>>()
		.join("\n");

	Ok(Snapshot {
		Id:Each.Id.clone(),
		Reads,
		Digest:crate::Model::Digest_Of(&Joined),
	})
}

/// Fold the public families' projections into `View` rows: one view per
/// family that declares a `Projection` - `Id` `Store/<Title>`, `Element`
/// `Store`, `Reads` `[Family]`, `Output` `<Title>.md`, `Derivation`
/// `Store::Model`, shared (`Anonymous: true`). Sorted by `Id`.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let _ = Store;

	let mut Out:Vec<Type> = Vec::new();

	for Each in crate::Family::Public() {
		if Each.Projection.is_none() {
			continue;
		}

		Out.push(Type {
			Id:format!("Store/{}", Each.Title),
			Element:String::from("Store"),
			Reads:vec![Each.Name.to_string()],
			Output:format!("{}.md", Each.Title),
			Derivation:String::from("Store::Model"),
			Anonymous:true,
			Key:String::new(),
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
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

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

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

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
}
