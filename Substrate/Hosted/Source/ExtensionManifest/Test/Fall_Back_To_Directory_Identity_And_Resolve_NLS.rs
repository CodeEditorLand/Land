//! # Hosted::ExtensionManifest::Test::Fall_Back_To_Directory_Identity_And_Resolve_NLS: directory identity fallback and NLS resolution

#[test]
fn Fn() {
	let Parsed = Parse("acme.widget", &json!({}));

	assert_eq!(Parsed.ID, "acme.widget");

	assert_eq!(Parsed.Publisher, "acme");

	assert_eq!(Parsed.Name, "widget");

	assert_eq!(Parsed.Version, "0.0.0");

	let NLS = Messages(&json!({
		"ignored": 42,
		"object": {"message": "Object Title"},
		"title": "Widget"
	}));

	let mut Manifest = json!({"displayName": "%title%", "other": "%missing%"});

	Resolve(&mut Manifest, &NLS);

	assert_eq!(Manifest["displayName"], "Widget");

	assert_eq!(Manifest["other"], "%missing%");

	assert!(ContainsPlaceholders(&json!({"a": ["%key%"]})));

	assert!(!ContainsPlaceholders(&json!({"a": ["plain"]})));
}

use serde_json::json;

use crate::ExtensionManifest::{
	Localization::{
		ContainsPlaceholders::Fn as ContainsPlaceholders,
		Messages::Fn as Messages,
		Resolve::Fn as Resolve,
	},
	Parse::Fn as Parse,
};
