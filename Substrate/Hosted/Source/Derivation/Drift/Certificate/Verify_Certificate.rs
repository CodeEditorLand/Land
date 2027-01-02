//! # Hosted::Derivation::Drift::Certificate::Verify_Certificate: verify one committed certificate with the canonical tree resolver

/// Verify one committed certificate artifact: structural `Verify`, digest
/// `Fresh`, generator/domain `Verify_Authority`, and canonical-byte equality
/// with `Fresh` rendered through `Hosted::Provenance::Emit::JSON`.
pub fn Fn(
	Root: &Path,

	Relative: &str,

	Fresh: &Certificate,

	Generator: &Generator,
) -> Vec<Finding> {
	Verify_Certificate_With(Root, Relative, Fresh, Generator, |_, _| None)
}

use std::path::Path;

use crate::{Derivation::Certificate, Provenance::Emit::Generator};

use super::super::Finding::Struct as Finding;
use super::Verify_Certificate_With::Fn as Verify_Certificate_With;
