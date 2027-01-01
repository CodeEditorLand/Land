//! # LibraryStore::Upstream::ContributionExtension: one built-in extension's normalized contributions
//!
//! ## Contract
//!
//! - `ContributionExtension` rows MUST record one built-in extension manifest's
//!   normalized contribution declarations: identity and entry fields, declared
//!   and normalized activation events, dependencies, enabled API proposals,
//!   command ids and the typed `contributes` projections (menus, keybindings,
//!   configuration defaults, configuration properties, views, view containers,
//!   languages, grammars, themes, section counts and the typed `SectionEntries`
//!   rows for every contributes section).
//! - The row key MUST be the extension `ID`.
//! - A row without an id MUST be refused.
//! - The nested contribution structs are the single typed shape every reader
//!   uses; `Default` on each struct lets an absent contribution default to an
//!   empty list exactly as the normalized fact did.

/// One manifest menu entry.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionMenu {
	pub Menu: String,

	pub Command: String,

	pub When: String,

	pub Group: String,
}

/// One manifest keybinding entry.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionKeybinding {
	pub Command: String,

	pub Key: String,

	pub When: String,

	pub Platform: String,
}

/// One manifest configuration default (`contributes.configurationDefaults`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionConfigurationDefault {
	pub Key: String,

	pub Value: serde_json::Value,
}

/// One manifest configuration property (`contributes.configuration`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionConfiguration {
	pub Key: String,

	pub Type: String,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Default: Option<serde_json::Value>,

	pub Description: String,

	pub MarkdownDescription: String,

	pub Scope: String,

	pub Enum: Vec<serde_json::Value>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Items: Option<serde_json::Value>,

	pub Tags: Vec<String>,
}

/// One manifest view (`contributes.views`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionView {
	pub ID: String,

	pub Container: String,

	pub Name: String,

	pub When: String,
}

/// One manifest view container (`contributes.viewsContainers`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionViewContainer {
	pub ID: String,

	pub Location: String,

	pub Title: String,
}

/// One manifest language declaration (`contributes.languages`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionLanguage {
	pub ID: String,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Aliases: Option<Vec<String>>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Extensions: Option<Vec<String>>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub Filenames: Option<Vec<String>>,

	#[serde(skip_serializing_if = "Option::is_none")]
	pub FilenamePatterns: Option<Vec<String>>,

	/// Upstream `contributes.languages[].mimetypes` in manifest order; `None`
	/// for a pre-mimetypes contribution fact.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Mimetypes: Option<Vec<String>>,
}

/// One manifest grammar declaration (`contributes.grammars`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionGrammar {
	pub Language: String,

	pub ScopeName: String,

	pub Path: String,
}

/// One manifest theme declaration (`contributes.themes`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionTheme {
	pub ID: String,

	pub Kind: String,

	pub Label: String,

	pub UITheme: String,

	pub Path: String,
}

/// One manifest section count (`Sections`).
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionSection {
	pub Name: String,

	pub Count: u32,
}

/// One typed contributes section entry (`SectionEntries`): the classified
/// section key, the group key for object-grouped sections, the array index or
/// group ordinal, the extracted entry identifier and the complete declared
/// value verbatim. `Value` keeps the full upstream entry lossless.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct ExtensionSectionEntry {
	pub Section: String,

	pub Group: String,

	pub Index: u32,

	pub ID: String,

	pub Value: serde_json::Value,
}

Family! {

	ContributionExtension,

	Schema: "Land.Knowledge.ContributionExtension/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionExtension::Const,

	Title: "ContributionExtensions",

	Projection: "contributionExtensions",

	Key_Mode: Summary,

	Field {
		/// The extension identifier (e.g. `GitHub.copilot-chat`).
		ID: String,

		/// The extension directory under the pinned `extensions` tree.
		#[serde(default)]
		Directory: String,

		#[serde(default)]
		Version: String,

		#[serde(default)]
		Main: String,

		#[serde(default)]
		Browser: String,

		/// The declared activation events.
		#[serde(default)]
		ActivationEvents: Vec<String>,

		/// The normalized activation-event union.
		#[serde(default)]
		NormalizedActivationEvents: Vec<String>,

		/// The implicit activation events derived from contributes sections.
		#[serde(default)]
		ImplicitActivationEvents: Vec<String>,

		#[serde(default)]
		ExtensionDependencies: Vec<String>,

		#[serde(default)]
		ExtensionPack: Vec<String>,

		#[serde(default)]
		EnabledAPIProposals: Vec<String>,

		/// The contributed command ids.
		#[serde(default)]
		Commands: Vec<String>,

		#[serde(default)]
		Menus: Vec<ExtensionMenu>,

		#[serde(default)]
		Keybindings: Vec<ExtensionKeybinding>,

		#[serde(default)]
		ConfigurationDefaults: Vec<ExtensionConfigurationDefault>,

		#[serde(default)]
		Configurations: Vec<ExtensionConfiguration>,

		#[serde(default)]
		Views: Vec<ExtensionView>,

		#[serde(default)]
		ViewContainers: Vec<ExtensionViewContainer>,

		#[serde(default)]
		Languages: Vec<ExtensionLanguage>,

		#[serde(default)]
		Grammars: Vec<ExtensionGrammar>,

		#[serde(default)]
		Themes: Vec<ExtensionTheme>,

		#[serde(default)]
		Sections: Vec<ExtensionSection>,

		/// The typed entry rows for every contributes section.
		#[serde(default)]
		SectionEntries: Vec<ExtensionSectionEntry>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from(
				"a contribution extension needs an id",
			));
		}

		Ok(())
	},

	Message: "every contribution extension names its id and typed contribution rows",
}

use std::path::Path;

use Tabular::Storage::Table;
