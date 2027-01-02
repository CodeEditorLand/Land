//! # LibraryStore::Workflow::Procedure::Advance: advance one step of a procedure plan: the pure transition function over `Step` rows
//!
//! ## Contract
//!
//! - The runner folds the plan, calls one handler per hook and records what the
//!   handler produced. `Advance` is that record: it finds the step for the hook
//!   in the plan's procedure, checks the lifecycle transition and stamps the
//!   outcome, digest, command, gate and receipt onto a clone of the plan.
//!
//! ## Limits
//!
//! - An empty plan: refused, a plan needs steps.
//! - A hook with no step in the plan: refused, naming the hook.
//! - An outcome outside `Ran`, `Refused` or `Settled`: refused, naming the
//!   outcome.
//! - A transition other than `Pending -> Ran|Refused` or `Ran -> Settled`:
//!   refused, naming the step id and the current and next outcome.
//! - A `Ran` or `Settled` step without a digest: refused, naming the step.

/// Advance one step of a procedure plan: find the step for `Hook`, check the
/// transition and stamp `Outcome`, `Digest`, `Command`, `Gate` and `Receipt`
/// onto a clone of the plan.
pub fn Fn(
	Steps: &[crate::Workflow::Step::Type],

	Hook: &str,

	Outcome: &str,

	Digest: &str,

	Command: &str,

	Gate: &str,

	Receipt: &str,
) -> Result<Vec<crate::Workflow::Step::Type>, String> {
	let First = S!(Let_Some(Steps.first(), First, {
		return Err(String::from("a procedure plan needs steps"));
	}));

	let ID = format!("{}/{}", First.Procedure, Hook);

	let mut Updated = Steps.to_vec();

	let Step =
		S!(Let_Some(Updated.iter_mut().find(|Each| Each.ID == ID), Step, {
			return Err(format!(
				"procedure plan `{}` has no step for hook `{Hook}`",
				First.Procedure
			));
		}));

	S!(Guard(
		matches!(Outcome, "Ran" | "Refused" | "Settled"),
		format!("step `{}` has unknown outcome `{Outcome}`", Step.ID)
	));

	let Allowed = match Step.Outcome.as_str() {
		"Pending" => matches!(Outcome, "Ran" | "Refused"),

		"Ran" => Outcome == "Settled",

		_ => false,
	};

	S!(Guard(
		Allowed,
		format!(
			"step `{}` cannot move from `{}` to `{Outcome}`",
			Step.ID, Step.Outcome
		)
	));

	if matches!(Outcome, "Ran" | "Settled") && Digest.is_empty() {
		return Err(format!("step `{}` needs a digest", Step.ID));
	}

	Step.Outcome = Outcome.to_string();

	Step.Digest = Digest.to_string();

	Step.Command = Command.to_string();

	Step.Gate = Gate.to_string();

	Step.Receipt = Receipt.to_string();

	Ok(Updated)
}

use super::*;
