//! # LibraryStore::Runtime::Junction::Producer: the producer side of a junction

/// The producer side of a junction.
///
/// The seam: the consumer or assembler supplies the producer, the store owns
/// the junction. A producer realizes the bytes at the address it will publish
/// and calls `Publish`; it cannot fabricate the record.
pub trait JunctionProducer {
	fn Produce(&self, Need: Need<'_>, Store: &Path) -> Result<(), String>;
}

use super::*;
