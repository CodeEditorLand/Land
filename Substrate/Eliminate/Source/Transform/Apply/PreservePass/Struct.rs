//! # Eliminate::Transform::Apply::PreservePass::Struct: the first usable binding

/// The visitor that stops at the first block with a usable binding.
pub(super) struct ApplyPreservePass<'a> {
	/// The options the eligibility decision reads.
	pub(super) Options: &'a Options::ContractOptionsRow,

	/// The source text the byte spans are resolved against.
	pub(super) Working: &'a str,

	/// The text after the first usable binding, once one is found.
	pub(super) Found: Option<String>,
}

mod Try;

mod Visit;

use crate::Contract::Options;
