//! # Hosted::ExtensionCompatibility::Test::Range::Preserve_Package_Placement_Semantics_In_NPM_Ranges: preserve package placement semantics in npm ranges

#[test]
fn Fn() {
	for (Range, Version, Expected) in [
		(">=18", "20.11.1", true),
		(">=18", "16.20.0", false),
		("^18.0.0", "18.20.4", true),
		("^18.0.0", "19.0.0", false),
		("~20.11.0", "20.11.5", true),
		("~20.11.0", "20.12.0", false),
		("18.x", "18.2.0", true),
		("18.x", "19.0.0", false),
		(">=16 <19", "18.0.0", true),
		(">=16 <19", "20.0.0", false),
		("^0.2.3", "0.2.9", true),
		("^0.2.3", "0.3.0", false),
		("^0.0.3", "0.0.3", true),
		("^0.0.3", "0.0.4", false),
		("20 || 22", "22.0.0", true),
		("20 || 22", "21.0.0", false),
		("18.0.0 - 20.0.0", "19.0.0", true),
		("18.0.0 - 20.0.0", "21.0.0", false),
		("<=18.2", "18.2.9", true),
		("<=18.2", "18.3.0", false),
		("=18.2.3", "18.2.3", true),
		("=18.2.3", "18.2.4", false),
		(">18.2", "18.3.0", true),
		(">18.2", "18.2.9", false),
		(">= 18.0.0", "18.0.1", true),
		("^18.0.0", "v18.19.0", true),
	] {
		assert_eq!(
			Satisfies(Range, Version),
			Some(Expected),
			"{Range} against {Version}"
		);
	}

	for Range in ["latest", "npm:node@18", "!=18.0.0", ">=abc", "1.2.3.4"] {
		assert_eq!(Satisfies(Range, "20.0.0"), None, "{Range}");
	}

	assert_eq!(Normalize_Range("  "), "*");

	assert_eq!(Normalize_Range(" ^1.2.3 "), "^1.2.3");

	assert!(Accepts("^1.0.0", Some("1.4.0")));

	assert!(!Accepts("^1.0.0", Some("2.0.0")));

	assert!(Accepts("^1.0.0", None));

	assert!(Exact_Pin("=0.0.2-205", "0.0.2-205"));

	assert!(Exact_Pin("v0.0.2-205", "0.0.2-205"));

	assert!(!Exact_Pin("^0.0.2-205", "0.0.2-205"));
}

use crate::ExtensionCompatibility::Range::Accepts::Fn as Accepts;
use crate::ExtensionCompatibility::Range::Exact_Pin::Fn as Exact_Pin;
use crate::ExtensionCompatibility::Range::Normalize_Range::Fn as Normalize_Range;
use crate::ExtensionCompatibility::Range::Satisfies::Fn as Satisfies;
