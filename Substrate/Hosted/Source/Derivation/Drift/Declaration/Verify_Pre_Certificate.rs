//! # Hosted::Derivation::Drift::Declaration::Verify_Pre_Certificate: verify every non-certificate part of one declaration

/// Verify every non-certificate part of one declaration into `Findings`.
pub(super) fn Fn<F>(
	Declaration: &Struct,

	Resolve: &F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let Regen = Declaration.Generator.Regen.as_str();

	let Label = Artifact_Label(Declaration);

	let mut Findings: Vec<Finding> = Vec::new();

	Findings.extend(Verify_Outputs(
		&Declaration.Root,
		&Declaration.Outputs,
		&Declaration.Scopes,
		Label,
		Regen,
	));

	Findings.extend(Verify_Inputs_With(
		&Declaration.Root,
		&Declaration.Inputs,
		Regen,
		Resolve,
	));

	Findings.extend(Verify_Rows(&Declaration.Rows, Regen));

	for Each in &Declaration.Findings {
		if Each.Severity == Severity::Error {
			Findings.push(Finding::New(
				Kind::FindingError,
				Each.Subject.clone().unwrap_or_default(),
				format!(
					"{Label} finding {}: {}; regenerate with: {Regen}",
					Each.Code, Each.Message
				),
				Regen,
			));
		}
	}

	Findings
}

use std::path::Path;

use crate::{Certificate::DigestRow, Derivation::Severity};

use super::super::Artifact::Verify_Outputs::Fn as Verify_Outputs;
use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
use super::super::Input::Verify_Inputs_With::Fn as Verify_Inputs_With;
use super::super::RowSet::Verify_Rows::Fn as Verify_Rows;
use super::{Artifact_Label::Fn as Artifact_Label, Struct};
