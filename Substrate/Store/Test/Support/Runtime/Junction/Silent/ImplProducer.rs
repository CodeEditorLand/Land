//! # LibraryStore::Test::Support::Runtime::Junction::Silent::ImplProducer: silent producer trait impl
//!
//! ## Contract
//!
//! - `Producer::JunctionProducer` counts calls and reports success without
//!   publishing.

impl Producer_Trait for JunctionSilent {
	fn Produce(
		&self,

		_Need: LibraryStore::Runtime::Poll::Need::PollNeed<'_>,

		_Store: &Path,
	) -> Result<(), String> {
		self.Calls.set(self.Calls.get() + 1);

		Ok(())
	}
}

use std::path::Path;

use LibraryStore::Runtime::Junction::Producer::JunctionProducer as Producer_Trait;

use super::JunctionSilent;
