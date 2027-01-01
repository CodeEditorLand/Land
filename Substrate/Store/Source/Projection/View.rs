//! # LibraryStore::Projection::View: read-only derived declarations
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

	Table: Tabular::Storage::Table::Foundation::Store::View::Const,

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

		/// Where the view came from (`LibraryStore::Build::Model`, `Rest`, `Maintain`).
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
	pub ID: String,

	pub Reads: Vec<(String, String)>,

	pub Digest: String,
}

#[path = "View/Refresh.rs"]
pub mod Refresh;

#[path = "View/Refresh_For.rs"]
pub mod Refresh_For;

#[path = "View/Snapshot_Of.rs"]
pub mod Snapshot_Of;

#[path = "View/Derive.rs"]
pub mod Derive;

#[path = "View/For_Element.rs"]
pub mod For_Element;

#[path = "View/Reading.rs"]
pub mod Reading;
