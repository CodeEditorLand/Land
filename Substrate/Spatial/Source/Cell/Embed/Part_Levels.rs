//! # Spatial::Cell::Embed::Part_Levels: levels per path part
//!
//! ## Contract
//!
//! - `Const` MUST be the levels each hierarchy path part contributes: four
//!   levels = eight bits of the part's hash, so a path prefix is the parent
//!   cell.
//!
//! ## Limits
//!
//! - A fixed constant.

/// Levels each hierarchy path part contributes: four levels = eight bits of
/// the part's hash, so a path prefix is the parent cell.
pub const Const: u8 = 4;
