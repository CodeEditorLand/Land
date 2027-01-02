//! # Hosted::ExtensionCompatibility::Test::VSIX::Type_VSIX_Fields_Facts_And_Pins: type VSIX fields, facts and pins

#[test]
fn Fn() {
	assert!(Validate_Field("name", "my-extension").is_ok());

	assert!(Validate_Field("version", "1.2.3-beta+build").is_ok());

	for Bad in ["", "..", "../evil", "a/b", "a\\b", "a:b", "trailing."] {
		assert!(
			Validate_Field("name", Bad).is_err(),
			"{Bad} must be refused"
		);
	}

	assert!(Is_Safe_Pin_Segment("ms-vscode.js-debug"));

	assert!(!Is_Safe_Pin_Segment("../escape"));

	let Facts = Manifest_Facts(&json!({
		"name": "js-debug",
		"publisher": "ms-vscode",
		"version": "1.151.0"
	}))
	.expect("manifest facts");

	assert_eq!(Facts.Publisher, "ms-vscode");

	assert_eq!(Facts.Name, "js-debug");

	assert_eq!(Facts.Version, "1.151.0");

	assert_eq!(
		Manifest_Facts(&json!({ "publisher": "p", "version": "1.0.0" })),
		Err(Refusal::ManifestFieldMissing { Field: "name" })
	);

	let Parsed = crate::ExtensionManifest::Parse::Fn(
		"ms-vscode.js-debug",
		&json!({
			"name": "js-debug",
			"publisher": "ms-vscode",
			"version": "1.151.0"
		}),
	);

	assert!(
		Pin_Matches_Manifest("ms-vscode.js-debug", "1.151.0", &Parsed)
			.Is_Compatible()
	);

	assert!(
		Pin_Matches_Manifest("ms-vscode.other", "1.151.0", &Parsed)
			.Refusals()
			.iter()
			.any(|Each| {
				matches!(Each, Refusal::PinMismatch { Field: "name", .. })
			})
	);
}

use serde_json::json;

use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::VSIX::Is_Safe_Pin_Segment::Fn as Is_Safe_Pin_Segment;
use crate::ExtensionCompatibility::VSIX::Manifest_Facts::Fn as Manifest_Facts;
use crate::ExtensionCompatibility::VSIX::Pin_Matches_Manifest::Fn as Pin_Matches_Manifest;
use crate::ExtensionCompatibility::VSIX::Validate_Field::Fn as Validate_Field;
