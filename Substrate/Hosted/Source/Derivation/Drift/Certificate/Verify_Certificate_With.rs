//! # Hosted::Derivation::Drift::Certificate::Verify_Certificate_With: verify one committed certificate with a caller-supplied digest resolver

/// `Verify_Certificate` with a caller-supplied digest resolver for rows whose
/// digest convention is owned by the generator instead of
/// `Hosted::Digest::Tree`; it has the same shape as
/// `Hosted::Certificate::Fresh::With`.
pub fn Fn<F>(
	Root: &Path,

	Relative: &str,

	Fresh: &Certificate,

	Generator: &Generator,

	Resolve: F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let Regen = Generator.Regen.as_str();

	let mut Findings: Vec<Finding> = Vec::new();

	let Committed = match crate::Certificate::Read(Root, Relative) {
		Ok(Committed) => Committed,

		Err(Why) => {
			Findings.push(Finding::New(
				Kind::CertificateProblem,
				Relative,
				format!(
					"certificate {Relative} cannot be read: {Why}; \
					 regenerate with: {Regen}"
				),
				Regen,
			));

			return Findings;
		},
	};

	let Push = |Findings: &mut Vec<Finding>, Problem: Problem| {
		let Subject = match Problem.Path.is_empty() {
			true => Relative.to_string(),

			false => Problem.Path.clone(),
		};

		Findings.push(Finding::New(
			Kind::CertificateProblem,
			Subject,
			format!(
				"certificate {Relative}: {}: {}; regenerate with: {Regen}",
				Problem.Code, Problem.Detail
			),
			Regen,
		));
	};

	for Problem in crate::Certificate::Verify(&Committed) {
		Push(&mut Findings, Problem);
	}

	for Problem in crate::Certificate::Fresh::With(&Committed, Root, Resolve) {
		Push(&mut Findings, Problem);
	}

	let Authority = Authority::New(&Generator.Domain, &Generator.ID);

	for Problem in crate::Certificate::Verify_Authority(&Committed, &Authority)
	{
		Push(&mut Findings, Problem);
	}

	let Expected = crate::Provenance::Emit::JSON(Fresh);

	let Actual = crate::Provenance::Emit::JSON(&Committed);

	match (Actual, Expected) {
		(Ok(Actual), Ok(Expected)) => {
			if Actual != Expected {
				Findings.push(Finding::New(
					Kind::CertificateDrift,
					Relative,
					format!(
						"certificate {Relative} differs from the fresh \
						 engine certificate rendered by \
						 Hosted::Provenance::Emit; regenerate with: {Regen}"
					),
					Regen,
				));
			}
		},

		(Err(Why), _) | (_, Err(Why)) => {
			Findings.push(Finding::New(
				Kind::CertificateProblem,
				Relative,
				format!(
					"certificate {Relative} cannot be rendered through \
					 Hosted::Provenance::Emit: {Why}; regenerate with: \
					 {Regen}"
				),
				Regen,
			));
		},
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

use std::path::Path;

use crate::{
	Certificate::{Authority, DigestRow, Problem},
	Derivation::Certificate,
	Provenance::Emit::Generator,
};

use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
