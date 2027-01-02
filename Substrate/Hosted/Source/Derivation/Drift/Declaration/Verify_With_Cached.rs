//! # Hosted::Derivation::Drift::Declaration::Verify_With_Cached: verify one full declaration with a digest resolver and cached certificate check

/// `Verify_With` with one caller-supplied pass-outcome cache for the
/// certificate check; outputs, inputs, rows and derivation findings keep the
/// existing uncached verification.
pub fn Fn<F, C>(
	Declaration: &Struct,

	Resolve: F,

	Cache: &C,
) -> Report
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
	C: Certificate_Outcome_Cache + ?Sized, {
	let mut Findings = Verify_Pre_Certificate(Declaration, &Resolve);

	if let (Some(Relative), Some(Fresh)) =
		(&Declaration.Certificate, &Declaration.Fresh_Certificate)
	{
		Findings.extend(Verify_Certificate_Cached(
			&Declaration.Root,
			Relative,
			Fresh,
			&Declaration.Generator,
			&Resolve,
			Cache,
		));
	}

	Findings.sort();

	Findings.dedup();

	Report {
		Findings,

		Artifacts: Compare_Outputs(&Declaration.Outputs),

		Rows: Declaration.Rows.clone(),
	}
}

use std::path::Path;

use crate::Certificate::DigestRow;

use super::super::Artifact::Compare_Outputs::Fn as Compare_Outputs;
use super::super::Certificate::{
	Certificate_Outcome_Cache::Trait as Certificate_Outcome_Cache,
	Verify_Certificate_Cached::Fn as Verify_Certificate_Cached,
};
use super::super::Report::Struct as Report;
use super::{Struct, Verify_Pre_Certificate::Fn as Verify_Pre_Certificate};
