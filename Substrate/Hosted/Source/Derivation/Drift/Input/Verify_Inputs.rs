//! # Hosted::Derivation::Drift::Input::Verify_Inputs: re-digest declared input rows and report drift

/// Re-digest declared input rows through `Hosted::Digest::Tree` and report
/// missing, unreadable, changed and unexpectedly present inputs.
pub fn Fn(
	Root: &Path,

	Inputs: &[DigestRow],

	Regen: &str,
) -> Vec<Finding> {
	Verify_Inputs_With(Root, Inputs, Regen, |_, _| None)
}

use std::path::Path;

use crate::Certificate::DigestRow;

use super::super::Finding::Struct as Finding;
use super::Verify_Inputs_With::Fn as Verify_Inputs_With;
