//! # Hosted::Derivation::Drift::Certificate::Verify_Certificate_Cached: verify one committed certificate through a caller-supplied pass-outcome cache

/// `Verify_Certificate_With` with one caller-supplied pass-outcome cache: a
/// hit returns no finding (the prior pass on the exact same identity proved
/// readability, structure, freshness, authority and canonical equality); a
/// miss runs the existing verifier and records only a zero-finding result.
pub fn Fn<F, C>(
	Root: &Path,

	Relative: &str,

	Fresh: &Certificate,

	Generator: &Generator,

	Resolve: F,

	Cache: &C,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
	C: Certificate_Outcome_Cache + ?Sized, {
	match Certificate_Verification_Identity(
		Root, Relative, Fresh, Generator, &Resolve,
	) {
		Some(Identity) if Cache.Probe(&Identity) => Vec::new(),

		Some(Identity) => {
			let Findings = Verify_Certificate_With(
				Root, Relative, Fresh, Generator, Resolve,
			);

			if Findings.is_empty() {
				Cache.Record(&Identity);
			}

			Findings
		},

		None => {
			Verify_Certificate_With(Root, Relative, Fresh, Generator, Resolve)
		},
	}
}

use std::path::Path;

use crate::{
	Certificate::DigestRow,
	Derivation::Certificate,
	Provenance::Emit::Generator,
};

use super::super::Finding::Struct as Finding;
use super::{
	Certificate_Outcome_Cache::Trait as Certificate_Outcome_Cache,
	Certificate_Verification_Identity::Fn as Certificate_Verification_Identity,
	Verify_Certificate_With::Fn as Verify_Certificate_With,
};
