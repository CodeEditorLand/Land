//! # LibraryStore::Upstream::RouteShell: Sky's shell variants mapped onto Wind's routes
//!
//! ## Contract
//!
//! - `RouteShell` rows MUST record one shell variant: `Variant`, `Page`,
//!   `RouteID`, `Routes`, `Boot`, `PackName`, `Desktop` and `Origin`
//!   (`Common::Domain::RouteShell::Table::Const#<Variant>`, the canonical table
//!   row identity).
//! - The row key MUST be `Variant`.
//! - A row without a variant, page, route id or origin MUST be refused.

Family! {

	RouteShell,

	Schema: "Land.Knowledge.RouteShell/dev",

	Table: Tabular::Storage::Table::Upstream::RouteShell::Const,

	Title: "RouteShells",

	Projection: "routeShell",

	Key_Mode: Summary,

	Field {
		/// The shell variant name (e.g. `Browser`, `Mountain`).
		Variant: String,

		/// The route URL the shell page is served at.
		Page: String,

		/// The representative Wind route id.
		RouteID: String,

		/// Every Wind route id the shell serves, in declaration order.
		#[serde(default)]
		Routes: Vec<String>,

		/// Whether the page is a bundled route.
		Boot: bool,

		/// The bundled pack name, or empty for a non-bundled row.
		PackName: String,

		/// The embedder identifier (`desktop` or `browser`).
		Desktop: String,

		/// The upstream origin: `Common::Domain::RouteShell::Table::Const#<Variant>`.
		Origin: String,
	},

	Key: |Each: &Type| Each.Variant.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Variant.is_empty()

			|| Each.Page.is_empty()

			|| Each.RouteID.is_empty()

			|| Each.Origin.is_empty()

		{
			return Err(String::from(
				"a route shell needs a variant, page, route id and origin",
			));
		}

		Ok(())
	},

	Message: "every route shell names its page, route ids and origin",
}

use std::path::Path;

use Tabular::Storage::Table;
