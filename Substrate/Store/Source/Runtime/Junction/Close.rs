//! # LibraryStore::Runtime::Junction::Close: close one junction: resolve, ask the producer to realize it once when not closed, resolve again, and refuse by name when it is still not closed

/// Close one junction: resolve; when it is not closed, ask the producer to
/// realize it once; resolve again; refuse by name when it is still not closed.
pub fn Fn(
	Store: &Path,

	Need: &Need<'_>,

	Producer: &dyn Producer::JunctionProducer,
) -> Result<Junction::JunctionJunction, String> {
	let First = super::Fn(Store, Need)?;

	if First.State == State::JunctionStateEnum::Closed {
		return Ok(First);
	}

	Producer.Produce(*Need, Store)?;

	let Second = super::Fn(Store, Need)?;

	if Second.State == State::JunctionStateEnum::Closed {
		return Ok(Second);
	}

	Err(format!(
		"junction `{}` is still {} after the producer ran",
		Second.Sentence(),
		Second.State.Word()
	))
}

use super::{Producer::JunctionProducer as _, *};
