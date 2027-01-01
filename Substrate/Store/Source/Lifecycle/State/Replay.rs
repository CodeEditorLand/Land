//! # LibraryStore::Lifecycle::State::Replay: derive the delta rows and final state from steps
//!
//! ## Contract
//!
//! - `Fn(<Start>, <Steps>) -> Result`: each delta MUST be built from the state
//!   before it and applied through `State::Apply::Fn`, so the derived rows are
//!   exactly the ones a replay checks.
//! - Refuses through `State::Apply::Fn` when a step does not chain (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Pure; no store is opened.

/// Derive the `Delta` rows and the final `State` from a starting state and the
/// ordered steps.
pub fn Fn(
	Start: &crate::Lifecycle::State::Type,

	Steps: &[crate::Lifecycle::State::Step::StateStepRow],
) -> Result<
	(crate::Lifecycle::State::Type, Vec<crate::Lifecycle::Delta::Type>),
	String,
> {
	let mut One = Start.clone();

	let mut Out: Vec<crate::Lifecycle::Delta::Type> = Vec::new();

	for Step in Steps {
		let Delta = crate::Lifecycle::Delta::Type {
			AfterDigest: Step.AfterDigest.clone(),

			BeforeDigest: One.ContentDigest.clone(),

			Changes: Step.Changes.clone(),

			DirtyFrom: One.Dirty,

			DirtyTo: Step.Dirty,

			State: One.Key(),

			VersionFrom: One.Version,

			VersionTo: Step.VersionTo,
		};

		One = crate::Lifecycle::State::Apply::Fn(&One, &Delta)?;

		Out.push(Delta);
	}

	Ok((One, Out))
}
