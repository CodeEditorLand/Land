//! # Hosted::ExtensionManifest::Projection::ContributionRows: the camelCase contribution wire rows

/// Project the normalized activation and contribution rows onto the camelCase
/// wire boundary Mountain and Cocoon consume.
pub fn Fn(Manifest: &Manifest) -> Value {
	json!({
		"activationEvents": &Manifest.NormalizedActivationEvents,
		"commands": &Manifest.Commands,
		"configurationDefaults": &Manifest.ConfigurationDefaults,
		"configurations": &Manifest.Configurations,
		"declaredActivationEvents": &Manifest.ActivationEvents,
		"grammars": &Manifest.Grammars,
		"implicitActivationEvents": &Manifest.ImplicitActivationEvents,
		"keybindings": &Manifest.Keybindings,
		"languages": &Manifest.Languages,
		"menus": &Manifest.Menus,
		"sectionEntries": &Manifest.SectionEntries,
		"sections": &Manifest.Sections,
		"themes": &Manifest.Themes,
		"viewContainers": &Manifest.ViewContainers,
		"views": &Manifest.Views,
	})
}

use serde_json::{Value, json};

use super::super::Manifest::Struct as Manifest;
