//! # Hosted::ExtensionManifest::Test::Emit_Held_Law_Rows_For_Absent_Optional_Wire_Fields: emit held law rows for absent optional wire fields

/// Contract law rows: absent optional wire fields obey the absence law and
/// the closed status family round-trips.
#[test]
fn Fn() {
	let Parsed = Parse("acme.widget", &json!({}));

	let Wire = Normalized(&Parsed);

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Absence(
		Wire.get("displayName"),
		"absent optional displayName is omitted",
	));

	Rows.push(Carrier::Verify_Absence(
		Wire.get("main"),
		"absent optional main is omitted",
	));

	Rows.push(Carrier::Verify_Absence(
		Wire.get("manifest"),
		"the raw manifest is omitted from the wire row",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

use serde_json::json;

use crate::ExtensionManifest::Parse::Fn as Parse;
use crate::ExtensionManifest::Projection::Normalized::Fn as Normalized;
