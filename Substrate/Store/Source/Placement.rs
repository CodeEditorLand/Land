//! # Store::Placement: a build-time placement a reducer applies
//!
//! ## Contract
//!
//! - `Placement` rows `{ Id, Owner, From, To, Regime, Derivation }` MUST record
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

	Table: Placement,

	Title: "Placements",

	Projection: "placements",

	Field {
		/// Stable identity of the placement.
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Owner.is_empty()

			|| Each.From.is_empty()

			|| Each.To.is_empty()

		{
			return Err(String::from(
				"a placement needs an id, owner, source and destination",
			));
		}

		if Each.From.starts_with('/') || Each.To.starts_with('/') {
			return Err(format!(
				"placement {} is not repo-relative: {} -> {}",

				Each.Id, Each.From, Each.To
			));
		}

		Ok(())
	},

	Message: "every placement names its id, owner, source, destination and regime",
}

/// The placements the build declares, from the inline build-script copies they
/// replace.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Id:&str, Owner:&str, From:&str, To:&str, Regime:&str| {
		Type {
			Id:String::from(Id),

			Owner:String::from(Owner),

			From:String::from(From),

			To:String::from(To),

			Regime:String::from(Regime),

			Derivation:String::from("store:placement-defaults"),
		}
	};

	vec![
		// Sky's Node shell is the page the node server renders; the build
		// places it where `webClientServer` reads it (`NodeShell.Placement`).
		Row(
			"Sky/NodeShell",
			"Sky",
			"Element/Sky/Target/Node/index.html",
			"Element/Rest/Target/Microsoft/VSCode/out/vs/code/browser/\
			 workbench/workbench.html",
			"Variant=Node",
		),
	]
}
