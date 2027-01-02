//! # Hosted::ExtensionCompatibility::Test::Dependency::Preserve_Dependency_Order_And_Refuse_Missing_Entries: preserve dependency order and refuse missing entries

#[test]
fn Fn() {
	let Value = json!({
		"extensionDependencies": ["vscode.b", "vscode.a", "vscode.b"]
	});

	assert_eq!(
		Declared_Dependencies_Of(&Value),
		vec![
			String::from("vscode.b"),
			String::from("vscode.a"),
			String::from("vscode.b")
		]
	);

	let Manifest = json!({
		"engines": { "vscode": "^1.80.0" },
		"extensionDependencies": ["vscode.b", "vscode.a"],
		"name": "ext",
		"publisher": "publisher",
		"version": "1.0.0"
	});

	let Parsed = crate::ExtensionManifest::Parse::Fn("ext", &Manifest);

	assert_eq!(
		Missing_Dependencies(&Parsed, &[String::from("VSCODE.B")]),
		vec![String::from("vscode.a")]
	);

	assert!(
		Evaluate_Dependencies(
			&Parsed,
			&[String::from("vscode.b"), String::from("vscode.a")]
		)
		.Is_Compatible()
	);

	assert!(
		Evaluate_Dependencies(&Parsed, &[])
			.Refusals()
			.iter()
			.any(|Each| matches!(Each, Refusal::DependencyMissing { .. }))
	);
}

use serde_json::json;

use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::Dependency::Declared_Dependencies_Of::Fn as Declared_Dependencies_Of;
use crate::ExtensionCompatibility::Dependency::Evaluate_Dependencies::Fn as Evaluate_Dependencies;
use crate::ExtensionCompatibility::Dependency::Missing_Dependencies::Fn as Missing_Dependencies;
