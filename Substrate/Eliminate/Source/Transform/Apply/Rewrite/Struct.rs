//! # Eliminate::Transform::Apply::Rewrite::Struct: the transformer that removes bindings

/// The transformer that removes single-use bindings.
pub(super) struct ApplyRewrite<'a> {
	/// True when at least one binding was removed.
	pub(super) Changed: bool,

	pub(super) Options: &'a Options::ContractOptionsRow,
}

mod Eliminate;

mod VisitMut;

use crate::Contract::Options;
