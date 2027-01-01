//! # LibraryStore::Test::Support::Runtime::Junction::Realize::ImplProducer: realizing producer trait impl
//!
//! ## Contract
//!
//! - `Producer::JunctionProducer` publishes the fixture tree and counts calls.

impl Producer_Trait for JunctionRealize {
	fn Produce(
		&self,

		_Need: LibraryStore::Runtime::Poll::Need::PollNeed<'_>,

		Store: &Path,
	) -> Result<(), String> {
		self.Calls.set(self.Calls.get() + 1);

		LibraryStore::Runtime::Publish::Fn(
			Store, "Rest", "Tree", &self.Tree, "Server",
		)
		.map(|_| ())
	}
}

use std::path::Path;

use LibraryStore::Runtime::Junction::Producer::JunctionProducer as Producer_Trait;

use super::JunctionRealize;
