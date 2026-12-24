//! # Eliminate::Transform::Analyze::Splice::Support::Value: value-shape helpers
//!
//! ## Contract
//!
//! - Declares `Escapes`, `Owned`, `OwnedMethod`, `UnitLike` and
//!   `UnitLikeBlock`; each child owns one value-shape concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Escapes;

pub(in super::super) mod Owned;

pub(in super::super) mod OwnedMethod;

pub(in super::super) mod UnitLike;

pub(in super::super) mod UnitLikeBlock;
