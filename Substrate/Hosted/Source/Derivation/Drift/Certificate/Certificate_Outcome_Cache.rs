//! # Hosted::Derivation::Drift::Certificate::Certificate_Outcome_Cache: caller-supplied pass-outcome cache for one certificate verification

/// Caller-supplied pass-outcome cache for one certificate verification.
///
/// The shared verification ledger (`Validate::Incremental` in Maintain)
/// implements this trait; Hosted never owns a second cache.
pub trait Trait {
	/// Whether a prior passing verification exists for `Identity`.
	fn Probe(&self, Identity: &str) -> bool;

	/// Record one passing verification for `Identity`.
	fn Record(&self, Identity: &str);
}
