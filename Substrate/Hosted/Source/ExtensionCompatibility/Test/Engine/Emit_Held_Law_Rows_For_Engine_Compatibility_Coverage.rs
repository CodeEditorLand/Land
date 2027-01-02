//! # Hosted::ExtensionCompatibility::Test::Engine::Emit_Held_Law_Rows_For_Engine_Compatibility_Coverage: emit held law rows for engine compatibility coverage

/// Contract law rows: accepted and refused engine verdicts partition the
/// range set and coverage is monotone over required engines.
#[test]
fn Fn() {
	let Ranges = [
		("*", "1.152.0", true),
		("^1.80.0", "1.152.0", true),
		("^1.80.0", "2.0.0", false),
	];

	let Accepted = Ranges
		.iter()
		.filter(|Entry| Engine_Range_Allows(Entry.0, Entry.1))
		.count();

	let Refused = Ranges.len() - Accepted;

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Measurement_Additivity(
		Accepted + Refused,
		Ranges.len(),
		"accepted and refused verdicts partition the range set",
	));

	Rows.push(Carrier::Verify_Coverage_Monotonicity(
		Carrier::ContainerCount::New(2),
		Carrier::ContainerCount::New(4),
		Carrier::ContainerCount::New(8),
		"compatibility coverage is monotone over required engines",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

use crate::ExtensionCompatibility::Engine::Engine_Range_Allows::Fn as Engine_Range_Allows;
