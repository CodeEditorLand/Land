//! # LibraryStore::Runtime::Junction::Close

use super::*;

use super::Producer::Trait as _;

/// Close one junction: resolve; when it is not closed, ask the producer to
/// realize it once; resolve again; refuse by name when it is still not closed.
pub fn Fn(
	Store:&Path,

	Need:&Need<'_>,

	Producer:&dyn Producer::Trait,
) -> Result<Junction::Struct, String> {
	let First = super::Fn(Store, Need)?;

	if First.State == State::Enum::Closed {
		return Ok(First);
	}

	Producer.Produce(*Need, Store)?;

	let Second = super::Fn(Store, Need)?;

	if Second.State == State::Enum::Closed {
		return Ok(Second);
	}

	Err(format!(
		"junction `{}` is still {} after the producer ran",
		Second.Sentence(),
		Second.State.Word()
	))
}
