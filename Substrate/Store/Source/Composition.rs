//! # LibraryStore::Composition: which capabilities a build composition provides
//!
//! ## Contract
//!
//! - `Composition` rows MUST list the capabilities and source-tree roots one
//!   composition provides; a root provides every capability whose `Tree` is
//!   that root by closure.
//! - Rows MUST be declared through `Family!` (`Projection: "compositions"`);
//!   validation MUST read `Capability`, refusing an unknown capability at write
//!   and reporting it by `Composition_Consistent`.
//! - A composition without an id MUST be refused at write; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - The selected composition is the single input to cfg generation, route
//!   tables and the compile manifest.
//! - Declaration only; no second capability list.

Family! {

	Composition,

	Schema: "Land.Knowledge.Composition/dev",

	Table: Composition,

	Title: "Compositions",

	Projection: "compositions",

	Field {
		ID: String,

		Capabilities: Vec<String>,

		/// Source-tree roots this composition provides (capability closure).
		#[serde(default)]
		Roots: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a composition needs an id"));
		}

		if Each.Capabilities.is_empty() && Each.Roots.is_empty() {
			return Err(format!(
				"composition `{}` names no capabilities and no roots",

				Each.ID
			));
		}

		let Known = S!(crate::Capability::Read(Store) |> Default);

		for Named in &Each.Capabilities {
			S!(Guard(
				Known.iter().any(|One| &One.ID == Named),

				format!(
					"composition `{}` names capability `{Named}` that \
					 does not exist",
					Each.ID
				)
			));
		}

		for Root in &Each.Roots {
			if Root.is_empty() {
				return Err(format!(
					"composition `{}` names an empty root",

					Each.ID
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
			ID:String::from("Desktop+Sky"),

			Capabilities:vec![
				String::from("CommandRelay"),

				String::from("Window"),

				String::from("DocumentService"),
			],

			Roots:Vec::new(),
		},

		Type {
			ID:String::from("Headless"),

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

	Provides(Composition, &Capability.ID)

		|| (!Capability.Tree.is_empty()
			&& Composition.Roots.iter().any(|Root| Root == &Capability.Tree))
}

/// Whether a composition provides a capability named by id, looking the
/// capability up for its tree.
pub fn Provides_With(
	Capabilities:&[crate::Capability::Type],

	Composition:&Type,

	ID:&str,
) -> bool {

	if Provides(Composition, ID) {
		return true;
	}

	Capabilities
		.iter()
		.find(|Each| Each.ID == ID)
		.map(|Each| Provides_Capability(Composition, Each))
		.unwrap_or(false)
}
