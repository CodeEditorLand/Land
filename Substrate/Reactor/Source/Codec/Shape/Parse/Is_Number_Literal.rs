//! # Reactor::Codec::Shape::Parse::Is_Number_Literal: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Number_Literal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `S` is exactly a numeric literal (decimal, hex, binary or octal,
/// with optional `_` separators between digits). BigInt literals with a
/// trailing `n` are intentionally not numeric literal shapes; they fall
/// through to `Unknown`.
pub(super) fn Fn(S: &str) -> bool { Parse_Number_Literal(S).is_some() }


use super::Parse_Number_Literal::Fn as Parse_Number_Literal;
