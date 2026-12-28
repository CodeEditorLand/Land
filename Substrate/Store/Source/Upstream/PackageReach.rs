//! # LibraryStore::Upstream::PackageReach: which compiled side reaches each package
//!
//! ## Contract
//!
//! - `PackageReach` rows MUST record one package: `Package` (the module
//!   specifier), `Dynamic` (known only to the placement superset), `Reachable`
//!   (reached by the static reachability walk) and `Sides` (the sides that
//!   reach it).
//! - The row key MUST be the package name.
//! - A row without a package name MUST be refused.

Family! {

	PackageReach,

	Schema: "Land.Knowledge.PackageReach/dev",

	Table: Tabular::Storage::Table::Upstream::PackageReach::Const,

	Title: "Packages",

	Projection: "packages",

	Key_Mode: Summary,

	Field {
		/// The package specifier (e.g. `@hpke/core`).
		Package: String,

		/// Whether the package is known only to the placement superset.
		#[serde(default)]
		Dynamic: bool,

		/// Whether the static reachability walk reaches the package.
		Reachable: bool,

		/// The sides that reach the package.
		#[serde(default)]
		Sides: Vec<String>,
	},

	Key: |Each: &Type| Each.Package.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Package.is_empty() {
			return Err(String::from("a package reach row needs a package"));
		}

		Ok(())
	},

	Message: "every package reach row names its package and sides",
}

use std::path::Path;

use Tabular::Storage::Table;
