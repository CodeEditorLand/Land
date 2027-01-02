//! # Hosted::Derivation::Drift::Declaration::Verify_Cached: verify one full declaration with the canonical tree resolver and cached certificate check

/// `Verify` with one caller-supplied pass-outcome cache for the certificate
/// check and the canonical tree resolver.
pub fn Fn<C>(Declaration: &Struct, Cache: &C) -> Report
where
	C: Certificate_Outcome_Cache + ?Sized, {
	Verify_With_Cached(Declaration, |_, _| None, Cache)
}

use super::super::Certificate::Certificate_Outcome_Cache::Trait as Certificate_Outcome_Cache;
use super::super::Report::Struct as Report;
use super::{Struct, Verify_With_Cached::Fn as Verify_With_Cached};
