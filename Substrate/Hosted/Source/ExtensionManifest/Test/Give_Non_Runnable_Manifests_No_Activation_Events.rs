//! # Hosted::ExtensionManifest::Test::Give_Non_Runnable_Manifests_No_Activation_Events: no activation events without main or browser

#[test]
fn Fn() {
	let Manifest = json!({
		"activationEvents": ["*"],
		"contributes": {
			"commands": [{"command": "test.cmd"}],
			"terminal": {"profiles": [{"id": "profile.a"}]}
		},
		"name": "declarative",
		"publisher": "test"
	});

	assert!(Implicit_Activation_Events(&Manifest).is_empty());

	assert!(
		Normalized_Activation_Events(
			"test.declarative",
			&Manifest,
			&Implicit_Activation_Events(&Manifest)
		)
		.is_empty()
	);
}

use serde_json::json;

use crate::ExtensionManifest::Activation::Implicit_Activation_Events::Fn as Implicit_Activation_Events;
use crate::ExtensionManifest::Activation::Normalized_Activation_Events::Fn as Normalized_Activation_Events;
