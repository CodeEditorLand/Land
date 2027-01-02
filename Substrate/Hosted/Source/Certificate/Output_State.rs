//! # Hosted::Certificate::Output_State: shared declared-output state checking
//!
//! ## Contract
//!
//! - `State::Current`: every recorded output exists and matches its recorded
//!   digest; `State::Missing`: the recorded list is empty or any recorded output
//!   is currently `Missing`; `State::Changed`: every recorded output exists but
//!   at least one recorded digest differs.
//! - `Check(Root, Source, Vocabulary, Outputs) -> State`: re-digest every
//!   recorded output row through `Declared::Output` with the caller's `Source`
//!   and `Vocabulary`; an empty recorded list is `Missing` because it proves no
//!   output.
//! - `MUST` keep the Maintain `Declared::Outputs_Current` semantics exactly: a
//!   missing row short-circuits to `Missing`, otherwise a digest mismatch is
//!   `Changed` even when a later row would be missing only if that row is
//!   reached first-missing-wins in recorded order.
//!
//! ## Limits
//!
//! - Declared outputs only; `Hosted::Stage::Cache::Outputs_Current_At` keeps its
//!   own per-output class rules until the phase-3 migration.

use std::path::Path;

use super::Declared;

/// Result of checking recorded declared outputs against the current tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
	/// Every recorded output exists and matches its recorded digest.
	Current,

	/// The recorded list is empty or a recorded output is absent.
	Missing,

	/// A recorded output exists but its digest differs.
	Changed,
}

/// Check every recorded declared output through one source and vocabulary.
pub fn Check(
	Root: &Path,

	Source: &dyn Declared::Source,

	Vocabulary: &dyn Declared::Vocabulary,

	Outputs: &[crate::Stage::Cache::Output],
) -> State {
	if Outputs.is_empty() {
		return State::Missing;
	}

	let mut Result = State::Current;

	for Each in Outputs {
		let Row = Declared::Output(Root, Source, Vocabulary, &Each.At);

		if Row.Kind == "Missing" {
			return State::Missing;
		}

		if Row.SHA256 != Each.Digest {
			Result = State::Changed;
		}
	}

	Result
}
