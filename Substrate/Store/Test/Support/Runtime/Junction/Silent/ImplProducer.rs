//! # LibraryStore::Test::Support::Runtime::Junction::Silent::ImplProducer: silent producer trait impl
//!
//! ## Contract
//!
//! - `Producer::Trait` counts calls and reports success without publishing.

impl Producer_Trait for Struct {

	fn Produce(
		&self,

		_Need:LibraryStore::Runtime::Poll::Need::Struct<'_>,

		_Store:&Path,
	) -> Result<(), String> {
		self.Calls.set(self.Calls.get() + 1);

		Ok(())
	}
}

use std::path::Path;

use LibraryStore::Runtime::Junction::Producer::Trait as Producer_Trait;

use super::Struct;
