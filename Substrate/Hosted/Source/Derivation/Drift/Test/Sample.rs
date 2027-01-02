//! # Hosted::Derivation::Drift::Test::Sample: build one sample generator identity

/// Build one sample generator identity used by the drift tests.
pub(super) fn Fn() -> Generator {
	Generator::New(
		"Maintain Test",
		"test/1",
		"Maintain.Test",
		"Maintain Test",
	)
}

use crate::Provenance::Emit::Generator;
