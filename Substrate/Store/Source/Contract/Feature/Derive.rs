//! # LibraryStore::Contract::Feature::Derive: derive Feature rows from the VSCode declarations (`LibraryStore::Contract::Schema`) and the capabilities/routes the build already records

/// Derive Feature rows from the VSCode declarations
/// (`LibraryStore::Contract::Schema`) and the capabilities/routes the build
/// already records. The VSCode type is the power source: a capability id is
/// resolved to a declaration named `ID` or `I{ID}`; when none exists the row is
/// kept with an empty `Type` (a named hole).
pub fn Fn(Store: &Path) -> Result<Vec<Type>, String> {
	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Routes = crate::Contract::Route::Read(Store)?;

	let Schema = crate::Contract::Schema::Read(Store)?;

	// Both tables are asked about by name, once per capability. Indexed here,
	// the search is a lookup; scanned inline, it was a pass over every schema
	// row per capability - and two `format!` allocations per row per pass,
	// because the candidate spellings were built inside the predicate.
	let Schema_By_Name: BBTreeMap<&str, &crate::Contract::Schema::Type> =
		Schema.iter().map(|Each| (Each.Name.as_str(), Each)).collect();

	let mut Routes_By_Capability: BBTreeMap<
		&str,
		Vec<&crate::Contract::Route::Type>,
	> = BBTreeMap::new();

	for Route in &Routes {
		Routes_By_Capability
			.entry(Route.Capability.as_str())
			.or_default()
			.push(Route);
	}

	let mut Out: Vec<Type> = Vec::new();

	for Capability in &Capabilities {
		let Aliases: Vec<&str> = S!(Type_Aliases::Const
			.iter()
			.find(|(Name, _)| *Name == Capability.ID)
			.map(|(_, List)| List.to_vec())
			|> Default);

		let Named =
			|Spelling: String| -> Option<&crate::Contract::Schema::Type> {
				Schema_By_Name.get(Spelling.as_str()).copied()
			};

		let (Type, Element) = match Aliases
			.iter()
			.find_map(|Alias| Schema_By_Name.get(*Alias).copied())
			.or_else(|| {
				Named(Capability.ID.clone())
					.or_else(|| Named(format!("I{}", Capability.ID)))
			})
			.or_else(|| {
				Named(format!("{}Service", Capability.ID))
					.or_else(|| Named(format!("I{}Service", Capability.ID)))
			}) {
			Some(One) => {
				let Element = if One.Module.starts_with("vs/workbench/api") {
					"Rest"
				} else if One.Module.starts_with("vs/workbench") {
					"Sky"
				} else if One.Module.starts_with("vs/platform") {
					"Wind"
				} else {
					Capability.Provided_By.as_str()
				};

				(One.ID.clone(), Element.to_string())
			},

			None => (String::new(), Capability.Provided_By.clone()),
		};

		let mut Rails: Vec<String> =
			vec![format!("Capability/{}", Capability.ID)];

		match Routes_By_Capability.get(Capability.ID.as_str()) {
			Some(Named) => {
				for Route in Named {
					Rails.push(format!("Route/{}", Route.Command));
				}
			},

			None => {},
		}

		Out.push(Type {
			Capability: Capability.ID.clone(),

			Checks: vec![String::from("Rails_Current")],

			Element: Element.clone(),

			ID: Capability.ID.clone(),

			Macro: format!(
				"{}/Macro",
				if Element.is_empty() { "Unknown" } else { &Element }
			),

			Rails,

			Reducer: String::from("Rail::Reduce"),

			Type,
		});
	}

	Ok(Out)
}

use super::*;
