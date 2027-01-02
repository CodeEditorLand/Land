//! # Hosted::ExtensionManifest::Projection::Normalized: the Land.ExtensionManifest/1 normalized wire row

/// Project the typed manifest into the camelCase normalized extension row
/// tagged `Land.ExtensionManifest/1`: identity, entries, engines, contributes,
/// activation events, contribution rows and every manifest metadata field
/// Mountain's `ExtensionDescriptionStateDTO` and Cocoon's InitData carry.
/// Optional fields are omitted when absent so the row preserves the raw
/// manifest's absent-versus-empty distinction.
pub fn Fn(Manifest: &Manifest) -> Value {
	let mut Out = Map::new();

	Out.insert(
		String::from("activationEvents"),
		json!(&Manifest.NormalizedActivationEvents),
	);

	if let Some(Value) = &Manifest.AIKey {
		Out.insert(String::from("aiKey"), json!(Value));
	}

	if let Some(Value) = &Manifest.API {
		Out.insert(String::from("api"), json!(Value));
	}

	if let Some(Value) = &Manifest.Browser {
		Out.insert(String::from("browser"), json!(Value));
	}

	if let Some(Value) = &Manifest.Bugs {
		Out.insert(String::from("bugs"), json!(Value));
	}

	if let Some(Value) = &Manifest.Capabilities {
		Out.insert(String::from("capabilities"), json!(Value));
	}

	if let Some(Value) = &Manifest.Categories {
		Out.insert(String::from("categories"), json!(Value));
	}

	Out.insert(String::from("contributes"), Manifest.Contributes.clone());

	Out.insert(String::from("contributionRows"), ContributionRows(Manifest));

	Out.insert(
		String::from("declaredActivationEvents"),
		json!(&Manifest.ActivationEvents),
	);

	if let Some(Value) = &Manifest.Description {
		Out.insert(String::from("description"), json!(Value));
	}

	if let Some(Value) = &Manifest.DisplayName {
		Out.insert(String::from("displayName"), json!(Value));
	}

	Out.insert(
		String::from("enabledApiProposals"),
		json!(&Manifest.EnabledAPIProposals),
	);

	Out.insert(String::from("engines"), Manifest.Engines.clone());

	if Manifest.ExtensionDependenciesDeclared {
		Out.insert(
			String::from("extensionDependencies"),
			json!(&Manifest.ExtensionDependencies),
		);
	}

	if let Some(Value) = &Manifest.ExtensionKind {
		Out.insert(String::from("extensionKind"), json!(Value));
	}

	if Manifest.ExtensionPackDeclared {
		Out.insert(
			String::from("extensionPack"),
			json!(&Manifest.ExtensionPack),
		);
	}

	if let Some(Value) = &Manifest.Homepage {
		Out.insert(String::from("homepage"), json!(Value));
	}

	if let Some(Value) = &Manifest.Icon {
		Out.insert(String::from("icon"), json!(Value));
	}

	Out.insert(
		String::from("identifier"),
		json!({ "_lower": Manifest.ID.to_lowercase(), "value": &Manifest.ID }),
	);

	Out.insert(
		String::from("implicitActivationEvents"),
		json!(&Manifest.ImplicitActivationEvents),
	);

	if let Some(Value) = &Manifest.IsUnderDevelopment {
		Out.insert(String::from("isUnderDevelopment"), json!(Value));
	}

	if let Some(Value) = &Manifest.Keywords {
		Out.insert(String::from("keywords"), json!(Value));
	}

	if let Some(Value) = &Manifest.License {
		Out.insert(String::from("license"), json!(Value));
	}

	if let Some(Value) = &Manifest.Main {
		Out.insert(String::from("main"), json!(Value));
	}

	Out.insert(String::from("name"), json!(&Manifest.Name));

	if let Some(Value) = &Manifest.Preview {
		Out.insert(String::from("preview"), json!(Value));
	}

	Out.insert(String::from("publisher"), json!(&Manifest.Publisher));

	if let Some(Value) = &Manifest.Repository {
		Out.insert(String::from("repository"), json!(Value));
	}

	Out.insert(String::from("schema"), json!(Schema));

	if let Some(Value) = &Manifest.ModuleType {
		Out.insert(String::from("type"), json!(Value));
	}

	Out.insert(String::from("version"), json!(&Manifest.Version));

	Value::Object(Out)
}

use serde_json::{Map, Value, json};

use super::super::Manifest::Struct as Manifest;
use super::super::Schema::Const as Schema;
use super::ContributionRows::Fn as ContributionRows;
