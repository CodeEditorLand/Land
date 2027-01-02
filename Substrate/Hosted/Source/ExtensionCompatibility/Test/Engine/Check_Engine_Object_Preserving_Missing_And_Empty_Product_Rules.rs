//! # Hosted::ExtensionCompatibility::Test::Engine::Check_Engine_Object_Preserving_Missing_And_Empty_Product_Rules: manifest engines objects preserve missing and empty product rules

#[test]
fn Fn() {
	let Engines = json!({ "vscode": "^1.80.0" });

	assert!(Is_Engine_Compatible(&Engines, "1.152.0"));

	assert!(!Is_Engine_Compatible(&Engines, "1.79.0"));

	assert!(Is_Engine_Compatible(&Engines, ""));

	assert!(Is_Engine_Compatible(&json!({}), "1.152.0"));

	assert!(Is_Engine_Compatible(&json!({ "vscode": "*" }), "1.152.0"));
}

use serde_json::json;

use crate::ExtensionCompatibility::Engine::Is_Engine_Compatible::Fn as Is_Engine_Compatible;
