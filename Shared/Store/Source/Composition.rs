//! # Store::Composition: which capabilities a build composition provides
//!
//! ## What this is
//!
//! The `Composition` table: one authored row per composition (`Desktop+Sky`,
//! `Headless`, ...) listing the capabilities it provides. A composition selects
//! which generated cfg flags are on, which routes are compiled and which tokens
//! are forbidden in its binary.
//!
//! Declared through `Family!` (with `Projection: "compositions"`); validation
//! reads the `Capability` table, so a composition naming an unknown capability
//! is refused at write and reported by `Composition_Consistent`.
//!
//! ## Why it exists
//!
//! "Not necessary at all" is a property of a composition, not of the source. As
//! a record, the selected composition is the single input to cfg generation,
//! route tables and the expected compile manifest.
//!
//! ## What it refuses
//!
//! - A composition without an id: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

crate::Family! {

	Composition,

	Schema: "Land.Knowledge.Composition/dev",

	Table: Composition,

	Title: "Compositions",

	Projection: "compositions",

	Fields {
		Id: String,

		Capabilities: Vec<String>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a composition needs an id"));
		}

		if Each.Capabilities.is_empty() {
			return Err(format!(
				"composition `{}` names no capabilities",

				Each.Id
			));
		}

		let Known = crate::Capability::Read(Store).unwrap_or_default();

		for Named in &Each.Capabilities {
			if !Known.iter().any(|One| &One.Id == Named) {
				return Err(format!(
					"composition `{}` names capability `{Named}` that \
					 does not exist",
					Each.Id
				));
			}
		}

		Ok(())
	},

	Message: "every composition has an id and capabilities, and names existing capabilities",
}

/// The authored compositions.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Desktop+Sky"),

			Capabilities:vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],
		},
		Type {
			Id:String::from("Headless"),

			Capabilities:vec![String::from("DocumentService")],
		},
	]
}

/// Whether a composition provides a capability.
pub fn Provides(Composition:&Type, Capability:&str) -> bool {
	Capability.is_empty()
		|| Composition.Capabilities.iter().any(|Each| Each == Capability)
}
