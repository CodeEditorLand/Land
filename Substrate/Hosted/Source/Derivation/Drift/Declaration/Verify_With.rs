//! # Hosted::Derivation::Drift::Declaration::Verify_With: verify one full declaration with a caller-supplied digest resolver

/// `Verify` with a caller-supplied digest resolver for rows whose digest
/// convention is owned by the generator instead of `Hosted::Digest::Tree`
/// (for example `Target/Knowledge.redb#<Section>` certificate inputs); the
/// resolver is applied to declared input rows and the committed certificate.
pub fn Fn<F>(Declaration: &Struct, Resolve: F) -> Report
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let mut Findings = Verify_Pre_Certificate(Declaration, &Resolve);

	if let (Some(Relative), Some(Fresh)) =
		(&Declaration.Certificate, &Declaration.Fresh_Certificate)
	{
		Findings.extend(Verify_Certificate_With(
			&Declaration.Root,
			Relative,
			Fresh,
			&Declaration.Generator,
			&Resolve,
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
use super::super::Certificate::Verify_Certificate_With::Fn as Verify_Certificate_With;
use super::super::Report::Struct as Report;
use super::{Struct, Verify_Pre_Certificate::Fn as Verify_Pre_Certificate};
