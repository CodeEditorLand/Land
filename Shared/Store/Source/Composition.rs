//! # Store::Composition: which capabilities a build composition provides
//!
//! ## What this is
//!
//! The `Composition` table: one authored row per composition (`Desktop+Sky`,
//! `Headless`, ...) listing the capabilities and the source-tree roots it
//! provides. A composition selects which generated cfg flags are on, which
//! routes are compiled and which tokens are forbidden in its binary.
//!
//! Declared through `Family!` (with `Projection: "compositions"`); validation
//! reads the `Capability` table, so a composition naming an unknown capability
//! is refused at write and reported by `Composition_Consistent`.
//!
//! ## Why it exists
//!
//! "Not necessary at all" is a property of a composition, not of the source. As
//! a record, the selected composition is the single input to cfg generation,
//! route tables and the expected compile manifest. A root selects a whole
//! source tree: every capability whose `Tree` is that root is provided by
//! closure.
//!
//! ## What it refuses
//!
//! - A composition without an id: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use FactoryMacro::T;

Family! {

	Composition,

	Schema: "Land.Knowledge.Composition/dev",

	Table: Composition,

	Title: "Compositions",

	Projection: "compositions",

	Fields {
		Id: String,

		Capabilities: Vec<String>,

		/// Source-tree roots this composition provides (capability closure).
		#[serde(default)]
		Roots: Vec<String>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a composition needs an id"));
		}

		if Each.Capabilities.is_empty() && Each.Roots.is_empty() {
			return Err(format!(
				"composition `{}` names no capabilities and no roots",

				Each.Id
			));
		}

		let Known = T!(crate::Capability::Read(Store) |> Default);

		for Named in &Each.Capabilities {
			if !Known.iter().any(|One| &One.Id == Named) {
				return Err(format!(
					"composition `{}` names capability `{Named}` that \
					 does not exist",
					Each.Id
				));
			}
		}

		for Root in &Each.Roots {
			if Root.is_empty() {
				return Err(format!(
					"composition `{}` names an empty root",

					Each.Id
				));
			}
		}

		Ok(())
	},

	Message: "every composition has an id and capabilities or roots, and names existing capabilities",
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

			Roots:Vec::new(),
		},

		Type {
			Id:String::from("Headless"),

			Capabilities:Vec::new(),

			// Provided by closure: the `files` tree owns DocumentService.
			Roots:vec![String::from("files")],
		},
	]
}

/// Whether a composition provides a capability: listed directly, or through
/// the source tree the capability owns.
pub fn Provides(Composition:&Type, Capability:&str) -> bool {

	Capability.is_empty()

		|| Composition.Capabilities.iter().any(|Each| Each == Capability)
}

/// Whether a composition provides a capability row: listed by id, or through
/// one of its `Roots` matching the capability's `Tree`.
pub fn Provides_Capability(
	Composition:&Type,

	Capability:&crate::Capability::Type,
) -> bool {

	Provides(Composition, &Capability.Id)

		|| (!Capability.Tree.is_empty()
			&& Composition.Roots.iter().any(|Root| Root == &Capability.Tree))
}

/// Whether a composition provides a capability named by id, looking the
/// capability up for its tree.
pub fn Provides_With(
	Capabilities:&[crate::Capability::Type],

	Composition:&Type,

	Id:&str,
) -> bool {

	if Provides(Composition, Id) {
		return true;
	}

	Capabilities
		.iter()
		.find(|Each| Each.Id == Id)
		.map(|Each| Provides_Capability(Composition, Each))
		.unwrap_or(false)
}
