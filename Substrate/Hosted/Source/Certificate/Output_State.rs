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
//! - `Row_Check`: caller-owned current-digest reader for one recorded output row
//!   (`Digest(Root, At) -> Option<String>`, `None` when the row is not
//!   verifiable generically). `Check_Parallel(Root, Row_Check, Outputs)` verifies
//!   recorded outputs concurrently on the bounded derivation worker pool via
//!   `Execution::Parallel::Parallel_Map` and folds in input order: empty list or
//!   any `None` is `Missing`, any digest mismatch is `Changed`, otherwise
//!   `Current`. `Hosted::Stage::Cache::{Files_Current, Files_Current_At,
//!   Outputs_Current_At}` are thin `Row_Check` consumers over this state owner.
//! - `MUST` keep the Maintain `Declared::Outputs_Current` semantics exactly: a
//!   missing row short-circuits to `Missing`, otherwise a digest mismatch is
//!   `Changed` even when a later row would be missing only if that row is
//!   reached first-missing-wins in recorded order.
//!
//! ## Limits
//!
//! - Generic state folding only; per-output class rules (`File`/`File_Section`/
//!   `Directory`/`Section`/`Virtual`) stay with each caller's `Row_Check`/
//!   `Declared::Source` (`Hosted::Stage::Cache` and Maintain `Declared`).

use std::path::Path;

use super::Declared;

/// One caller-owned current-digest reader for one recorded output row.
pub trait Row_Check: Sync {
	/// Current digest of the output at `At` below `Root`; `None` when the row
	/// cannot be verified generically (treated as `Missing`).
	fn Digest(&self, Root: &Path, At: &str) -> Option<String>;
}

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

/// Fold per-output current digests in input order: any missing output makes the
/// set missing, otherwise any changed output makes it changed, otherwise current.
fn Fold(
	Current: impl IntoIterator<Item = Option<String>>,

	Outputs: &[crate::Stage::Cache::Output],
) -> State {
	let mut Changed = false;

	for (Current, Each) in Current.into_iter().zip(Outputs.iter()) {
		match Current {
			None => return State::Missing,

			Some(SHA256) if SHA256 != Each.Digest => Changed = true,

			Some(_) => {},
		}
	}

	match Changed {
		true => State::Changed,

		false => State::Current,
	}
}

/// Check recorded outputs concurrently through one caller-owned `Row_Check`;
/// results are folded in input order so the state is independent of scheduling.
pub fn Check_Parallel(
	Root: &Path,

	Checker: &dyn Row_Check,

	Outputs: &[crate::Stage::Cache::Output],
) -> State {
	if Outputs.is_empty() {
		return State::Missing;
	}

	let Current: Vec<Option<String>> =
		crate::Execution::Parallel::Parallel_Map(
			Outputs,
			crate::Execution::Worker::Derivation_Workers(),
			|_, Each| Checker.Digest(Root, &Each.At),
		);

	Fold(Current, Outputs)
}
