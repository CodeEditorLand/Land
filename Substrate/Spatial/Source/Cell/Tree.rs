//! # Spatial::Cell::Tree: parent, child, containment and range
//!
//! ## Contract
//!
//! - `Parent::Fn`, `Child::Fn`, `Contains::Fn`, `Range::Fn` and `Range_Of::Fn`
//!   MUST implement the u64 S2 layout with no external S2 crate.
//!
//! ## Limits
//!
//! - Pure u64 arithmetic only.

pub mod Child;

pub mod Contains;

pub mod Parent;

pub mod Range;

pub mod Range_Of;
