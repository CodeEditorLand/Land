//! # Reactor::Codec::Shape::Parse::Is_Dotted_Identifier: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Dotted_Identifier` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `Text` is dot-separated identifiers (`Foo`, `Foo.Bar`).
pub(super) fn Fn(Text: &str) -> bool {
	!Text.is_empty() && Text.split('.').all(Is_Identifier)
}


use super::Is_Identifier::Fn as Is_Identifier;
