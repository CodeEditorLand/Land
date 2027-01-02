//! # Hosted::ExtensionManifest::Projection::ToFactRow: the Land.VSCodeContributions/1 manifest fact row

/// Project the typed manifest into the exact `Land.VSCodeContributions/1`
/// manifest row Rest publishes.
pub fn Fn(Manifest: &Manifest, Directory: &str) -> Value {
	json!({
		"ActivationEvents": &Manifest.ActivationEvents,
		"Browser": Manifest.Browser.clone().unwrap_or_default(),
		"Commands": &Manifest.Commands,
		"ConfigurationDefaults": &Manifest.ConfigurationDefaults,
		"Configurations": &Manifest.Configurations,
		"Directory": Directory,
		"EnabledAPIProposals": &Manifest.EnabledAPIProposals,
		"ExtensionDependencies": &Manifest.ExtensionDependencies,
		"ExtensionPack": &Manifest.ExtensionPack,
		"Grammars": &Manifest.Grammars,
		"ID": &Manifest.ID,
		"ImplicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"Keybindings": &Manifest.Keybindings,
		"Languages": &Manifest.Languages,
		"Main": Manifest.Main.clone().unwrap_or_default(),
		"Menus": &Manifest.Menus,
		"NormalizedActivationEvents": &Manifest.NormalizedActivationEvents,
		"SectionEntries": &Manifest.SectionEntries,
		"Sections": &Manifest.Sections,
		"Themes": &Manifest.Themes,
		"Version": &Manifest.Version,
		"ViewContainers": &Manifest.ViewContainers,
		"Views": &Manifest.Views,
	})
}

use serde_json::{Value, json};

use super::super::Manifest::Struct as Manifest;
