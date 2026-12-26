//! # LibraryStore::Build::Generation::Artifact::Machine::Advance_From

impl<K:Kind_Trait> Struct<K> {

	/// Advance from an explicit state by one event.
	pub(super) fn Advance_From(
		&self,

		From:&str,

		Event:&str,
	) -> Result<String, String> {
		crate::Lifecycle::Machine::Advance::Fn(
			&self.Rows,

			"Generation",

			From,

			Event,
		)
	}
}

use super::{super::Kind::Trait as Kind_Trait, *};

use crate::Build::Generation::Effect;
