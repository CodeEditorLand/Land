//! # LibraryStore::Workflow::Procedure::Receipt: derive the receipt from a fully settled plan
//!
//! ## Contract
//!
//! - The receipt's output is the plan digest (`Plan_Digest::Fn`), its revision
//!   the plan's input, its rule the procedure id, its element `Maintain` and
//!   its verdict `admitted`; its gate is `Every_Settled_Step_Has_A_Receipt`
//!   and its id is `<profile>-<first 12 chars of the plan digest>`.
//! - A plan that ran every hook has one outcome: its receipt. Deriving the
//!   receipt from the step rows keeps the journal entry a function of what the
//!   steps recorded, instead of a separate fact a caller could disagree with.
//!
//! ## Limits
//!
//! - An empty plan: refused, a receipt needs steps.
//! - Any step not `Settled`: refused, naming the first such step and its
//!   outcome.

/// Derive the receipt from a fully settled plan, or name the first step that is
/// not settled.
pub fn Fn(
	Steps: &[crate::Workflow::Step::Type],
) -> Result<crate::Workflow::Receipt::Type, String> {
	if Steps.is_empty() {
		return Err(String::from("a procedure receipt needs steps"));
	}

	for Step in Steps {
		if Step.Outcome != "Settled" {
			return Err(format!(
				"step `{}` is {}: only a settled plan has a receipt",
				Step.ID, Step.Outcome
			));
		}
	}

	let Output = Plan_Digest::Fn(Steps);

	let Prefix: String = Output.chars().take(12).collect();

	Ok(crate::Workflow::Receipt::Type {
		Element: String::from("Maintain"),

		Gate: String::from("Every_Settled_Step_Has_A_Receipt"),

		ID: format!("{}-{}", Steps[0].Profile, Prefix),

		Output,

		Revision: Steps[0].Input.clone(),

		Rule: Steps[0].Procedure.clone(),

		Verdict: String::from("admitted"),
	})
}

use super::*;
