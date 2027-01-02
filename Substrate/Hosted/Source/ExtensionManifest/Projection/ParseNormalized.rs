//! # Hosted::ExtensionManifest::Projection::ParseNormalized: consume one normalized wire row back into the typed manifest

/// Consume one `Land.ExtensionManifest/1` normalized row back into the typed
/// manifest. Returns `None` for a foreign schema, a missing identity or a
/// malformed typed contribution row; callers then fall back to a legacy raw
/// manifest migration or skip the row.
pub fn Fn(Row: &Value) -> Option<Manifest> {
	if Row.get("schema").and_then(Value::as_str) != Some(Schema) {
		return None;
	}

	let Publisher = Row.get("publisher").and_then(Value::as_str)?.to_string();

	let Name = Row.get("name").and_then(Value::as_str)?.to_string();

	let Version = Row.get("version").and_then(Value::as_str)?.to_string();

	let ID = Row
		.pointer("/identifier/value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| format!("{Publisher}.{Name}"));

	let Contributes =
		Row.get("contributes").cloned().unwrap_or_else(|| json!({}));

	let Rows =
		Row.get("contributionRows").cloned().unwrap_or_else(|| json!({}));

	let Typed = |Key: &str| -> Option<Value> {
		Some(Rows.get(Key).cloned().unwrap_or_else(|| json!([])))
	};

	let Declared = match Row.get("declaredActivationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => {
			StringsOf(
				Row.get("activationEvents")
					.or_else(|| Rows.get("declaredActivationEvents")),
			)
		},
	};

	let Implicit = match Row.get("implicitActivationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => StringsOf(Rows.get("implicitActivationEvents")),
	};

	let NormalizedEvents = match Row.get("activationEvents") {
		Some(Each) => StringsOf(Some(Each)),

		None => StringsOf(Rows.get("activationEvents")),
	};

	Some(Manifest {
		ID,
		Publisher,
		Name,
		Version,
		DisplayName: Row
			.get("displayName")
			.and_then(Value::as_str)
			.map(str::to_string),
		Description: Row
			.get("description")
			.and_then(Value::as_str)
			.map(str::to_string),
		Main: Row.get("main").and_then(Value::as_str).map(str::to_string),
		Browser: Row.get("browser").and_then(Value::as_str).map(str::to_string),
		Engines: Row
			.get("engines")
			.cloned()
			.unwrap_or_else(|| json!({ "vscode": "*" })),
		Contributes,
		ActivationEvents: Declared,
		ImplicitActivationEvents: Implicit,
		NormalizedActivationEvents: NormalizedEvents,
		ExtensionDependencies: StringsOf(Row.get("extensionDependencies")),
		ExtensionDependenciesDeclared: Row
			.get("extensionDependencies")
			.is_some(),
		ExtensionPack: StringsOf(Row.get("extensionPack")),
		ExtensionPackDeclared: Row.get("extensionPack").is_some(),
		EnabledAPIProposals: StringsOf(Row.get("enabledApiProposals")),
		ModuleType: Row.get("type").and_then(Value::as_str).map(str::to_string),
		IsUnderDevelopment: Row
			.get("isUnderDevelopment")
			.and_then(Value::as_bool),
		Categories: OptionalStrings(Row, "categories"),
		Keywords: OptionalStrings(Row, "keywords"),
		Repository: OptionalValue(Row, "repository"),
		Bugs: OptionalValue(Row, "bugs"),
		Homepage: Row
			.get("homepage")
			.and_then(Value::as_str)
			.map(str::to_string),
		License: Row.get("license").and_then(Value::as_str).map(str::to_string),
		Icon: Row.get("icon").and_then(Value::as_str).map(str::to_string),
		AIKey: Row.get("aiKey").and_then(Value::as_str).map(str::to_string),
		ExtensionKind: OptionalValue(Row, "extensionKind"),
		Capabilities: OptionalValue(Row, "capabilities"),
		Preview: Row.get("preview").and_then(Value::as_bool),
		API: Row.get("api").and_then(Value::as_str).map(str::to_string),
		Commands: StringsOf(Rows.get("commands")),
		Menus: serde_json::from_value(Typed("menus")?).ok()?,
		Keybindings: serde_json::from_value(Typed("keybindings")?).ok()?,
		Configurations: serde_json::from_value(Typed("configurations")?)
			.ok()?,
		ConfigurationDefaults: serde_json::from_value(Typed(
			"configurationDefaults",
		)?)
		.ok()?,
		Views: serde_json::from_value(Typed("views")?).ok()?,
		ViewContainers: serde_json::from_value(Typed("viewContainers")?)
			.ok()?,
		Languages: serde_json::from_value(Typed("languages")?).ok()?,
		Grammars: serde_json::from_value(Typed("grammars")?).ok()?,
		Themes: serde_json::from_value(Typed("themes")?).ok()?,
		Sections: serde_json::from_value(Typed("sections")?).ok()?,
		SectionEntries: serde_json::from_value(Typed("sectionEntries")?)
			.ok()?,
	})
}

use serde_json::{Value, json};

use super::super::Manifest::Struct as Manifest;
use super::super::Raw::OptionalStrings::Fn as OptionalStrings;
use super::super::Raw::OptionalValue::Fn as OptionalValue;
use super::super::Raw::StringsOf::Fn as StringsOf;
use super::super::Schema::Const as Schema;
