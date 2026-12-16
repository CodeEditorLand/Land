//! # Store::Feature: a capability as an Element-owned unit
//!
//! ## What this is
//!
//! `Feature` rows: `{ Id, Element, Capability, Reducer, Macro, Checks, Rails,
//! Type }`
//! - one authored row per feature tying together the capability, the reducer
//! that reduces it, the macro that expands it and the rails it owns.
//!
//! Declared through `Family!`; validation reads `Capability`, `Reducer`,
//! `Schema`, `Rail` and `Check`, so a feature naming an absent row is refused
//! at write and reported by `Feature_Consistent`.
//!
//! ## Why it exists
//!
//! A feature is more than a capability id: it names its owner, its reducer, its
//! macro and its checks. The REPL and the gates read features from the store;
//! the implementation stays in the Element.
//!
//! ## What it refuses
//!
//! - A feature without an id, element or capability: refused at write.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

crate::Family! {

	Feature,

	Schema: "Land.Knowledge.Feature/dev",

	Table: Feature,

	Title: "Features",

	Projection: "features",

	Fields {
		Id: String,

		Element: String,

		Capability: String,

		Reducer: String,

		Macro: String,

		Checks: Vec<String>,

		Rails: Vec<String>,

		#[serde(default)]
		Type: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Element.is_empty()

			|| Each.Capability.is_empty()

		{
			return Err(String::from(
				"a feature needs an id, an element and a capability",
			));
		}

		let Capabilities = crate::Capability::Read(Store).unwrap_or_default();

		if !Capabilities.iter().any(|One| One.Id == Each.Capability) {
			return Err(format!(
				"capability `{}` is absent",

				Each.Capability
			));
		}

		let Reducers = crate::Reducer::Read(Store).unwrap_or_default();

		if !Reducers.iter().any(|One| One.Id == Each.Reducer) {
			return Err(format!("reducer `{}` is absent", Each.Reducer));
		}

		if !Each.Type.is_empty() {
			let Schema = crate::Schema::Read(Store).unwrap_or_default();

			if !Schema.iter().any(|One| One.Id == Each.Type) {
				return Err(format!(
					"feature type `{}` is not in Schema",

					Each.Type
				));
			}
		}

		let Rails = crate::Rail::Read(Store).unwrap_or_default();

		for Rail in &Each.Rails {
			if !Rails.iter().any(|One| &One.Id == Rail) {
				return Err(format!("feature rail `{Rail}` is absent"));
			}
		}

		let Checks = crate::Check::Read(Store).unwrap_or_default();

		for Check in &Each.Checks {
			if !Checks.iter().any(|One| &One.Id == Check) {
				return Err(format!("feature check `{Check}` is absent"));
			}
		}

		Ok(())
	},

	Message: "every feature names an existing capability, reducer, check and rail",
}

/// Meaning-aware aliases: a capability id that has no declaration of its own
/// name maps to the VSCode type that carries the same meaning.
pub const Type_Aliases:&[(&str, &[&str])] = &[
	("CommandRelay", &["ICommandService"]),
	(
		"DocumentService",
		&["IFileService", "ITextFileService", "IDocumentService"],
	),
	(
		"Window",
		&["IWindowsMainService", "IWindowState", "IWindowConfiguration"],
	),
];

/// Derive Feature rows from the VSCode declarations (`Store::Schema`) and the
/// capabilities/routes the build already records. The VSCode type is the power
/// source: a capability id is resolved to a declaration named `Id` or `I{Id}`;
/// when none exists the row is kept with an empty `Type` (a named hole).
pub fn Derive(Store:&Path) -> Result<Vec<Type>, String> {
	let Capabilities = crate::Capability::Read(Store)?;

	let Routes = crate::Route::Read(Store)?;

	let Schema = crate::Schema::Read(Store)?;

	// Both tables are asked about by name, once per capability. Indexed here,
	// the search is a lookup; scanned inline, it was a pass over every schema
	// row per capability - and two `format!` allocations per row per pass,
	// because the candidate spellings were built inside the predicate.
	let Schema_By_Name:BBTreeMap<&str, &crate::Schema::Type> =
		Schema.iter().map(|Each| (Each.Name.as_str(), Each)).collect();

	let mut Routes_By_Capability:BBTreeMap<&str, Vec<&crate::Route::Type>> =
		BBTreeMap::new();

	for Route in &Routes {
		Routes_By_Capability
			.entry(Route.Capability.as_str())
			.or_default()
			.push(Route);
	}

	let mut Out:Vec<Type> = Vec::new();

	for Capability in &Capabilities {
		let Aliases:Vec<&str> = Type_Aliases
			.iter()
			.find(|(Name, _)| *Name == Capability.Id)
			.map(|(_, List)| List.to_vec())
			.unwrap_or_default();

		let Named = |Spelling:String| -> Option<&crate::Schema::Type> {
			Schema_By_Name.get(Spelling.as_str()).copied()
		};

		let Found = Aliases
			.iter()
			.find_map(|Alias| Schema_By_Name.get(*Alias).copied())
			.or_else(|| {
				Named(Capability.Id.clone())
					.or_else(|| Named(format!("I{}", Capability.Id)))
			})
			.or_else(|| {
				Named(format!("{}Service", Capability.Id))
					.or_else(|| Named(format!("I{}Service", Capability.Id)))
			});

		let (Type, Element) = match Found {
			Some(One) => {
				let Element = if One.Module.starts_with("vs/workbench/api") {
					"Cocoon"
				} else if One.Module.starts_with("vs/workbench") {
					"Sky"
				} else if One.Module.starts_with("vs/platform") {
					"Wind"
				} else {
					Capability.Provided_By.as_str()
				};

				(One.Id.clone(), Element.to_string())
			},

			None => (String::new(), Capability.Provided_By.clone()),
		};

		let mut Rails:Vec<String> =
			vec![format!("Capability/{}", Capability.Id)];

		match Routes_By_Capability.get(Capability.Id.as_str()) {
			Some(Named) => {
				for Route in Named {
					Rails.push(format!("Route/{}", Route.Command));
				}
			},

			None => {},
		}

		Out.push(Type {
			Id:Capability.Id.clone(),

			Element:Element.clone(),

			Capability:Capability.Id.clone(),

			Reducer:String::from("Rail::Reduce"),

			Macro:format!(
				"{}/Macro",
				if Element.is_empty() { "Unknown" } else { &Element }
			),

			Checks:vec![String::from("Rails_Current")],

			Rails,

			Type,
		});
	}

	Ok(Out)
}
