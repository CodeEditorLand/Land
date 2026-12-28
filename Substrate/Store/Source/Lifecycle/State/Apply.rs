//! # LibraryStore::Lifecycle::State::Apply: apply one delta to a state
//!
//! ## Contract
//!
//! - `Fn(<State>, <Delta>) -> Result`: the version advances to `VersionTo`, the
//!   content digest becomes `AfterDigest` and `Dirty` becomes `DirtyTo`.
//! - `Fn` MUST refuse a delta for another state, from another version or
//!   expecting another digest (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure; the caller owns persistence.

/// Apply one delta to a state.
pub fn Fn(
	State:&crate::Lifecycle::State::Type,

	Delta:&crate::Lifecycle::Delta::Type,
) -> Result<crate::Lifecycle::State::Type, String> {

	if Delta.State != State.Key() {
		return Err(format!(
			"delta is for `{}`, not `{}`",

			Delta.State,

			State.Key()
		));
	}

	if Delta.VersionFrom != State.Version {
		return Err(format!(
			"delta starts at version {}, state is at {}",

			Delta.VersionFrom, State.Version
		));
	}

	if Delta.BeforeDigest != State.ContentDigest {
		return Err(format!(
			"delta expects digest `{}`, state has `{}`",

			Delta.BeforeDigest, State.ContentDigest
		));
	}

	let mut Next = State.clone();

	Next.Version = Delta.VersionTo;

	Next.ContentDigest = Delta.AfterDigest.clone();

	Next.Dirty = Delta.DirtyTo;

	Ok(Next)
}
