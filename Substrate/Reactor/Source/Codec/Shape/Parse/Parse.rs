//! # Reactor::Codec::Shape::Parse::Parse: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse type text into a structural shape.
pub fn Fn(Text: &str) -> Shape { Parse_At(Text, 0) }


use super::Parse_At::Fn as Parse_At;

use super::super::Shape;
