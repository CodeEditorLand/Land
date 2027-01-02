//! # Hosted::ExtensionManifest::Test::Omit_Absent_Optional_Fields_And_Reject_Foreign_Schemas: optional omission and foreign schema refusal

#[test]
fn Fn() {
	let Parsed = Parse("acme.widget", &json!({}));

	let Wire = Normalized(&Parsed);

	assert_eq!(Wire["schema"], Schema);

	assert!(Wire.get("displayName").is_none());

	assert!(Wire.get("description").is_none());

	assert!(Wire.get("main").is_none());

	assert!(Wire.get("browser").is_none());

	assert!(Wire.get("extensionDependencies").is_none());

	assert!(Wire.get("extensionPack").is_none());

	assert!(Wire.get("manifest").is_none());

	let Restored =
		ParseNormalized(&Wire).expect("minimal normalized row round-trips");

	assert_eq!(Restored.DisplayName, None);

	assert_eq!(Restored.Main, None);

	assert_eq!(Restored.ExtensionDependenciesDeclared, false);

	assert_eq!(Restored.ExtensionPackDeclared, false);

	let mut Foreign = Wire.clone();

	Foreign["schema"] = json!("Other.Manifest/1");

	assert!(ParseNormalized(&Foreign).is_none());
}

use serde_json::json;

use crate::ExtensionManifest::Parse::Fn as Parse;
use crate::ExtensionManifest::Projection::Normalized::Fn as Normalized;
use crate::ExtensionManifest::Projection::ParseNormalized::Fn as ParseNormalized;
use crate::ExtensionManifest::Schema::Const as Schema;
