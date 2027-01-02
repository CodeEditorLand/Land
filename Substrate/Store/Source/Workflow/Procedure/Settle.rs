//! # LibraryStore::Workflow::Procedure::Settle: settle a completed procedure plan: every step must be `Ran`, then each becomes `Settled` under one receipt id
//!
//! ## Contract
//!
//! - `Run` leaves each executed step `Ran` and `Advance` only moves one hook at
//!   a time; `Receipt` needs every step `Settled`.
//! - `Settle` is the pure bridge: it folds the whole ran plan into settled rows
//!   under one receipt id so the receipt can be derived from the plan itself.
//! - Each step becomes `Settled` with its own digest, command and gate
//!   preserved and the given receipt id stamped onto it.
//!
//! ## Limits
//!
//! - An empty plan: refused, a procedure plan needs steps.
//! - An empty receipt id: refused, a settled step needs a receipt id.
//! - A step whose outcome is not `Ran`: refused, naming the step and its
//!   outcome.
//! - A step id without the `<Procedure>/` prefix: refused, naming the step.

/// Settle a completed procedure plan: every step must be `Ran`; each becomes
/// `Settled` with its digest, command and gate preserved and the receipt id
/// stamped.
pub fn Fn(
	Steps: &[crate::Workflow::Step::Type],

	Receipt: &str,
) -> Result<Vec<crate::Workflow::Step::Type>, String> {
	if Steps.is_empty() {
		return Err(String::from("a procedure plan needs steps"));
	}

	if Receipt.is_empty() {
		return Err(String::from("a settled step needs a receipt id"));
	}

	let mut Out: Vec<crate::Workflow::Step::Type> = Steps.to_vec();

	for Step in Steps {
		if Step.Outcome != "Ran" {
			return Err(format!(
				"step `{}` is {}: only a ran step settles",
				Step.ID, Step.Outcome
			));
		}

		let Prefix = format!("{}/", Step.Procedure);

		let Hook = S!(Let_Some(Step.ID.strip_prefix(&Prefix), Hook, {
			return Err(format!(
				"step `{}` has no hook id under `{Prefix}`",
				Step.ID
			));
		}));

		Out = Advance::Fn(
			&Out,
			Hook,
			"Settled",
			&Step.Digest,
			&Step.Command,
			&Step.Gate,
			Receipt,
		)?;
	}

	Ok(Out)
}

use super::*;
