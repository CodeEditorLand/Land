//! # Hosted::ExtensionManifest::Test::Classify_Builtin_Inventory_Policy_Consistently: built-in inventory policy

#[test]
fn Fn() {
	let Deny = ["types", "out", "node_modules"];

	let TestOnly = ["vscode-api-tests", "vscode-test-resolver"];

	assert!(IsDeniedDirectory("types", &Deny));

	assert!(!IsDeniedDirectory("git", &Deny));

	assert!(IsTestOnlyExtension("vscode-test-resolver", &TestOnly));

	assert!(IsTestOnlyExtension("vscode-api-tests", &TestOnly));

	assert!(!IsTestOnlyExtension("git", &TestOnly));

	let Excluded = vec!["copilot".to_string()];

	assert!(!IsShippedBuiltin("copilot", &Excluded, &Deny, &TestOnly));

	assert!(!IsShippedBuiltin(
		"vscode-test-resolver",
		&Excluded,
		&Deny,
		&TestOnly
	));

	assert!(!IsShippedBuiltin("types", &Excluded, &Deny, &TestOnly));

	assert!(IsShippedBuiltin("git", &Excluded, &Deny, &TestOnly));

	assert!(!IsIncludedBuiltin(
		"vscode-test-resolver",
		&Excluded,
		&Deny,
		&TestOnly,
		false
	));

	assert!(IsIncludedBuiltin(
		"vscode-test-resolver",
		&Excluded,
		&Deny,
		&TestOnly,
		true
	));
}

use crate::ExtensionManifest::Inventory::{
	IsDeniedDirectory::Fn as IsDeniedDirectory,
	IsIncludedBuiltin::Fn as IsIncludedBuiltin,
	IsShippedBuiltin::Fn as IsShippedBuiltin,
	IsTestOnlyExtension::Fn as IsTestOnlyExtension,
};
