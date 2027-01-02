//! # Hosted::Derivation::Drift::Declaration::Verify: verify one full declaration with the canonical tree resolver

/// Verify one full declaration: outputs and scopes, declared inputs, redb row
/// sets, derivation error findings and the committed certificate.
pub fn Fn(Declaration: &Struct) -> Report {
	Verify_With(Declaration, |_, _| None)
}

use super::super::Report::Struct as Report;
use super::{Struct, Verify_With::Fn as Verify_With};
