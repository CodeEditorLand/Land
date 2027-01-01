//! # LibraryStore::Workflow::Decision: the record of a deliberate waiver, stub, refusal or mapping
//!
//! ## Contract
//!
//! - `Decision` rows `{ ID, Subject, Kind, Why, Gate }` MUST record one
//!   explicit decision (`Waiver`, `Stub`, `Refusal`, `Mapping`) with reason and
//!   enforcing gate.
//! - Rows MUST be declared through `Family!` (`Projection: "decisions"`); a
//!   decision without id, subject, kind, reason or gate MUST be refused.
//!
//! ## Limits
//!
//! - One row per deliberate decision; no silent waiver.
//! - Declaration only.

Family! {

	Decision,

	Schema: "Land.Knowledge.Decision/dev",

	Table: Tabular::Storage::Table::Model::State::Decision::Const,

	Title: "Decisions",

	Projection: "decisions",

	Field {
		ID: String,

		Subject: String,

		/// `Waiver` | `Stub` | `Refusal` | `Mapping` | `Ignore`.
		Kind: String,

		Why: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Subject.is_empty() || Each.Kind.is_empty() || Each.Why.is_empty() || Each.Gate.is_empty() {
			return Err(String::from("a decision needs an id, subject, kind, why and gate"));
		}

		S!(Guard(
			["Waiver", "Stub", "Refusal", "Mapping", "Ignore"].contains(&Each.Kind.as_str()),

			format!("decision `{}` has unknown kind `{}`", Each.ID, Each.Kind)
		));

		Ok(())
	},

	Message: "every decision names its id, subject, kind, why and gate",
}

/// The decisions the store records today.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Rest-Services-Wave"),

			Subject: String::from("Substrate/Store::Service"),

			Kind: String::from("Waiver"),

			Why: String::from(
				"the Service fact is derived by Rest; the store holds the \
				 rows, not the scanner",
			),

			Gate: String::from("cargo test -p Rest --test Model"),
		},
		Type {
			ID: String::from("Enclosing-Enums"),

			Subject: String::from("Substrate/Store::State"),

			Kind: String::from("Mapping"),

			Why: String::from(
				"State/Delta replay is the document edit flow, mapped from \
				 textfiles.ts and textModel.ts",
			),

			Gate: String::from("cargo test -p Store --test State"),
		},
		Type {
			ID: String::from("Route-OpenWalkthrough-Stub"),

			Subject: String::from(
				"Substrate/Store::Route::workbench.action.openWalkthrough",
			),

			Kind: String::from("Stub"),

			Why: String::from(
				"Mountain's CommandOpenWalkthrough is a native no-op: the \
				 walkthrough UI is a webview contribution not yet realised, \
				 so the route stays Stub rather than claiming Routed",
			),

			Gate: String::from("cargo test -p Store --test Model"),
		},
	]
}
