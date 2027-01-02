//! # LibraryStore::Runtime::Poll::Need: one artefact an Element requires

/// One artefact an Element requires.
///
/// Three fields and no more: an empty `Variant` means "any variant", which is
/// how a producer that ships one tree for every flavour satisfies a
/// variant-specific consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollNeed<'a> {
	pub From: &'a str,

	pub Kind: &'a str,

	pub Variant: &'a str,
}

use super::*;
