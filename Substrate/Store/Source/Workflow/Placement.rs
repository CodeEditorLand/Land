//! # LibraryStore::Workflow::Placement: a build-time placement a reducer applies
//!
//! ## Contract
//!
//! - `Placement` rows `{ ID, Owner, From, To, Regime, Derivation }` MUST record
//!   one artefact placed from repo-relative source to destination when its
//!   regime is active.
//! - A placement without id, owner, source or destination MUST be refused at
//!   write; a destination outside the Land tree MUST be refused
//!   (repo-relative).
//!
//! ## Limits
//!
//! - Applied by Maintain's `Place` reducer, not inline in a bundler hook.
//! - No ad-hoc `existsSync`/`copyFile` block beside a build.

Family! {

	Placement,

	Schema: "Land.Knowledge.Placement/dev",

	Table: Tabular::Storage::Table::Model::Policy::Placement::Const,

	Title: "Placements",

	Projection: "placements",

	Field {
		/// Stable identity of the placement.
		ID: String,

		/// The Element whose build output is placed.
		Owner: String,

		/// Repo-relative source address.
		From: String,

		/// Repo-relative destination address.
		To: String,

		/// `Key=Value` condition, or empty for every regime.
		Regime: String,

		/// The declaration that produced this row.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Owner.is_empty()

			|| Each.From.is_empty()

			|| Each.To.is_empty()

		{
			return Err(String::from(
				"a placement needs an id, owner, source and destination",
			));
		}

		let Outside = |One:&str| {
			One.starts_with('/') || One.contains('\\') || One.contains(":/")
		};

		if Outside(&Each.From) || Outside(&Each.To) {
			return Err(format!(
				"placement {} is not repo-relative: {} -> {}",

				Each.ID, Each.From, Each.To
			));
		}

		Ok(())
	},

	Message: "every placement names its id, owner, source, destination and regime",
}

/// The placements the build declares, from the inline build-script copies they
/// replace.
fn Defaults_Decl() -> Vec<Type> {

	// No placements: the node server renders the vanilla
	// `out/vs/code/browser/workbench/workbench.html` that `Rest` carries from
	// the pinned editor tree. Sky's Node shell used to overwrite that template
	// with a re-rendered subset of the same slots; it is retired so the
	// served page is the vanilla one.
	Vec::new()
}
