//! # Store::Decision: the record of a deliberate waiver, stub, refusal or mapping
//!
//! ## What this is
//!
//! `Decision` rows: `{ Id, Subject, Kind, Why, Gate }` - one row per explicit
//! decision about a subject (a requirement, a hole, a boundary): a `Waiver`, a
//! `Stub`, a `Refusal`, or a `Mapping`, with the reason and the gate that
//! enforces it.
//!
//! Declared through `Family!` (`Projection: "decisions"`).
//!
//! ## What it refuses
//!
//! - A decision without an id, subject, kind, reason or gate.

crate::Family! {

	Decision,

	Schema: "Land.Knowledge.Decision/dev",

	Table: Decision,

	Title: "Decisions",

	Projection: "decisions",

	Fields {
		Id: String,

		Subject: String,

		/// `Waiver` | `Stub` | `Refusal` | `Mapping` | `Ignore`.
		Kind: String,

		Why: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Subject.is_empty() || Each.Kind.is_empty() || Each.Why.is_empty() || Each.Gate.is_empty() {
			return Err(String::from("a decision needs an id, subject, kind, why and gate"));
		}

		if !["Waiver", "Stub", "Refusal", "Mapping", "Ignore"].contains(&Each.Kind.as_str()) {
			return Err(format!("decision `{}` has unknown kind `{}`", Each.Id, Each.Kind));
		}

		Ok(())
	},

	Message: "every decision names its id, subject, kind, why and gate",
}

/// The decisions the store records today.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Rest-Services-Wave"),

			Subject:String::from("Shared/Store::Service"),

			Kind:String::from("Waiver"),

			Why:String::from(
				"the Service fact is derived by Rest; the store holds the \
				 rows, not the scanner",
			),

			Gate:String::from("cargo test -p Rest --test Model"),
		},
		Type {
			Id:String::from("Enclosing-Enums"),

			Subject:String::from("Shared/Store::State"),

			Kind:String::from("Mapping"),

			Why:String::from(
				"State/Delta replay is the document edit flow, mapped from \
				 textfiles.ts and textModel.ts",
			),

			Gate:String::from("cargo test -p Store --test DocumentState"),
		},
		Type {
			Id:String::from("Route-OpenWalkthrough-Stub"),

			Subject:String::from(
				"Shared/Store::Route::workbench.action.openWalkthrough",
			),

			Kind:String::from("Stub"),

			Why:String::from(
				"Mountain's CommandOpenWalkthrough is a native no-op: the \
				 walkthrough UI is a webview contribution not yet realised, \
				 so the route stays Stub rather than claiming Routed",
			),

			Gate:String::from("cargo test -p Store --test Model"),
		},
	]
}
