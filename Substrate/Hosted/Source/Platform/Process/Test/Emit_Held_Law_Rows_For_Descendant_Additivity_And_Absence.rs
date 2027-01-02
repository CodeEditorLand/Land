//! # Hosted::Platform::Process::Test::Emit_Held_Law_Rows_For_Descendant_Additivity_And_Absence: emit held law rows for descendant additivity and absence

/// Contract law rows: descendant additivity, unknown-root absence and the
/// closed status family.
#[test]
fn Fn() {
	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Measurement_Additivity(
		Collect_Descendants(&[(10u32, 1u32), (11, 10), (12, 10)], 10).len(),
		2usize,
		"descendants count adds child rows",
	));

	Rows.push(Carrier::Verify_Absence(
		Collect_Descendants(&[(10u32, 1u32)], 1234).first().copied(),
		"unknown root has no descendants",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

use crate::Platform::Process::Native::Collect_Descendants::Fn as Collect_Descendants;
