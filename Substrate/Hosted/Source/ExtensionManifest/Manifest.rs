//! # Hosted::ExtensionManifest::Manifest: one parsed and normalized extension manifest

/// One parsed and normalized extension manifest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Struct {
	pub ID: String,

	pub Publisher: String,

	pub Name: String,

	pub Version: String,

	pub DisplayName: Option<String>,

	pub Description: Option<String>,

	pub Main: Option<String>,

	pub Browser: Option<String>,

	pub Engines: Value,

	pub Contributes: Value,

	pub ActivationEvents: Vec<String>,

	pub ImplicitActivationEvents: Vec<String>,

	pub NormalizedActivationEvents: Vec<String>,

	pub ExtensionDependencies: Vec<String>,

	pub ExtensionDependenciesDeclared: bool,

	pub ExtensionPack: Vec<String>,

	pub ExtensionPackDeclared: bool,

	pub EnabledAPIProposals: Vec<String>,

	pub ModuleType: Option<String>,

	pub IsUnderDevelopment: Option<bool>,

	pub Categories: Option<Vec<String>>,

	pub Keywords: Option<Vec<String>>,

	pub Repository: Option<Value>,

	pub Bugs: Option<Value>,

	pub Homepage: Option<String>,

	pub License: Option<String>,

	pub Icon: Option<String>,

	pub AIKey: Option<String>,

	pub ExtensionKind: Option<Value>,

	pub Capabilities: Option<Value>,

	pub Preview: Option<bool>,

	pub API: Option<String>,

	pub Commands: Vec<String>,

	pub Menus: Vec<MenuRow>,

	pub Keybindings: Vec<KeybindingRow>,

	pub Configurations: Vec<ConfigurationRow>,

	pub ConfigurationDefaults: Vec<ConfigurationDefaultRow>,

	pub Views: Vec<ViewRow>,

	pub ViewContainers: Vec<ViewContainerRow>,

	pub Languages: Vec<LanguageRow>,

	pub Grammars: Vec<GrammarRow>,

	pub Themes: Vec<ThemeRow>,

	pub Sections: Vec<SectionRow>,

	pub SectionEntries: Vec<SectionEntryRow>,
}

use serde_json::Value;

use super::Row::{
	ConfigurationDefaultRow::Struct as ConfigurationDefaultRow,
	ConfigurationRow::Struct as ConfigurationRow,
	GrammarRow::Struct as GrammarRow,
	KeybindingRow::Struct as KeybindingRow,
	LanguageRow::Struct as LanguageRow,
	MenuRow::Struct as MenuRow,
	SectionEntryRow::Struct as SectionEntryRow,
	SectionRow::Struct as SectionRow,
	ThemeRow::Struct as ThemeRow,
	ViewContainerRow::Struct as ViewContainerRow,
	ViewRow::Struct as ViewRow,
};
