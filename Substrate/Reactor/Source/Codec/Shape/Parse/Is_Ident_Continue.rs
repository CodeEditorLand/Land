//! # Reactor::Codec::Shape::Parse::Is_Ident_Continue: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Ident_Continue` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `Character` can continue an identifier.
pub(super) fn Fn(Character: char) -> bool {
	Character.is_ascii_alphanumeric() || Character == '_' || Character == '$'
}
