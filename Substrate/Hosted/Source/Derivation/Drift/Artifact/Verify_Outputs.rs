//! # Hosted::Derivation::Drift::Artifact::Verify_Outputs: verify declared outputs and owned scopes

/// Verify only declared outputs and owned scopes.
pub fn Fn(
	Root: &Path,

	Outputs: &[Artifact],

	Scopes: &[String],

	Label: &str,

	Regen: &str,
) -> Vec<Finding> {
	let mut Findings: Vec<Finding> = Vec::new();

	let mut Declared: BBTreeSet<String> = BBTreeSet::new();

	for Each in Outputs {
		Declared.insert(crate::Path::Relative_Or::Fn(Root, &Each.Path));
	}

	let Label = match Label.is_empty() {
		true => "artifact",

		false => Label,
	};

	for Each in Compare_Outputs(Outputs) {
		let Display = crate::Path::Relative_Or::Fn(Root, &Each.Path);

		match &Each.State {
			State::Fresh => {},

			State::Missing { Reason } => {
				Findings.push(Finding::New(
					Kind::MissingOutput,
					Display.clone(),
					format!(
						"{Label} {Display} is missing ({Reason}); regenerate \
					 with: {Regen}"
					),
					Regen,
				))
			},

			State::Stale { Committed, Fresh } => {
				Findings.push(Finding::New(
					Kind::StaleOutput,
					Display.clone(),
					format!(
						"{Label} {Display} is stale ({Committed} committed \
						 bytes, {Fresh} fresh bytes); regenerate with: \
						 {Regen}"
					),
					Regen,
				))
			},

			State::Extra => {},
		}
	}

	// Each owned scope's file walk is independent; walk the scopes
	// concurrently and fold in scope order below.
	#[cfg(not(target_family = "wasm"))]
	let Scope_Files_By_Scope: Vec<Vec<String>> =
		crate::Execution::Rayon::Map(Scopes, |Scope| Scope_Files(Root, Scope));

	#[cfg(target_family = "wasm")]
	let Scope_Files_By_Scope: Vec<Vec<String>> =
		Scopes.iter().map(|Scope| Scope_Files(Root, Scope)).collect();

	for Files in Scope_Files_By_Scope {
		for Relative in Files {
			if !Declared.contains(&Relative) {
				Findings.push(Finding::New(
					Kind::ExtraOutput,
					Relative.clone(),
					format!(
						"{Label} {Relative} is not declared by the fresh \
						 derivation; regenerate with: {Regen} or remove it"
					),
					Regen,
				));
			}
		}
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Derivation::Artifact;

use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
use super::{
	Compare_Outputs::Fn as Compare_Outputs,
	Scope_Files::Fn as Scope_Files,
	State::Enum as State,
};
