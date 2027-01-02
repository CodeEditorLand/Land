//! # Hosted::Derivation::Drift::Test::Memory_Cache::ImplOutcomeCache: record pass identities through the shared cache trait

impl Certificate_Outcome_Cache for super::Struct {
	fn Probe(&self, Identity: &str) -> bool {
		self.Passes
			.lock()
			.expect("cache lock")
			.iter()
			.any(|Each| Each == Identity)
	}

	fn Record(&self, Identity: &str) {
		self.Passes.lock().expect("cache lock").push(Identity.to_string());
	}
}

use super::super::super::Certificate::Certificate_Outcome_Cache::Trait as Certificate_Outcome_Cache;
