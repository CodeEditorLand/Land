//! # Hosted::ExtensionCompatibility::Test::Engine::Allow_Engine_Ranges_With_Shared_Semantics: engine ranges allow and refuse with shared semantics and typed refusal reasons

#[test]
fn Fn() {
	for (Range, Product, Expected) in [
		("*", "1.152.0", true),
		("^1.80.0", "1.152.0", true),
		("^1.80.0", "2.0.0", false),
		("^1.80.0", "1.79.9", false),
		(">=1.80.0", "1.152.0", true),
		(">=1.80.0", "1.79.9", false),
		("1.x.x", "1.152.0", true),
		("1.152.x", "1.152.3", true),
		("^1.152.0-20250101", "1.152.0", true),
		("^1.152.0-20250101", "1.152.0", true),
		("^0.10.0", "0.10.9", true),
		("^0.10.0", "0.11.0", false),
	] {
		assert_eq!(
			Engine_Range_Allows(Range, Product),
			Expected,
			"{Range} against {Product}"
		);
	}

	assert!(Engine_Range_Allows_At(
		"^1.152.0-20260101",
		"1.152.0",
		Some("2026-01-02")
	));

	assert!(!Engine_Range_Allows_At(
		"^1.152.0-20260101",
		"1.152.0",
		Some("2025-12-31")
	));

	assert_eq!(
		Evaluate_Engine_Range_At("^1.80.0", "1.152.0", None),
		Compatibility::Compatible
	);

	assert_eq!(
		Evaluate_Engine_Range_At("not-a-range", "1.152.0", None),
		Compatibility::Refused(vec![Refusal::EngineRangeUnparseable {
			Range: String::from("not-a-range"),
		}])
	);

	assert_eq!(
		Evaluate_Engine_Range_At("x.x.x", "1.152.0", None),
		Compatibility::Refused(vec![Refusal::EngineRangeNotSpecific {
			Range: String::from("x.x.x"),
		}])
	);

	assert_eq!(
		Evaluate_Engine_Range_At("^1.80.0", "1.0.0", None),
		Compatibility::Refused(vec![Refusal::EngineMismatch {
			Range: String::from("^1.80.0"),

			Product: String::from("1.0.0"),
		}])
	);
}

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::Engine::Engine_Range_Allows::Fn as Engine_Range_Allows;
use crate::ExtensionCompatibility::Engine::Engine_Range_Allows_At::Fn as Engine_Range_Allows_At;
use crate::ExtensionCompatibility::Engine::Evaluate_Engine_Range_At::Fn as Evaluate_Engine_Range_At;
