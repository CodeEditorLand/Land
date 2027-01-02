//! # Hosted::Derivation::Drift::Test::Memory_Cache: in-memory certificate pass-outcome cache for the cached verification test

/// In-memory `Certificate_Outcome_Cache` recording passing verification identities.
pub(super) struct Struct {
	Passes: std::sync::Mutex<Vec<String>>,
}

pub mod Count;

pub mod ImplOutcomeCache;

pub mod New;
