//! # Eliminate::Transform::Decide: which bindings a block may inline
//!
//! ## Contract
//!
//! - `Collect::Fn`: the structural filter that yields
//!   `Candidate::DecideCandidate` values.
//! - `Eligible::Fn`: every eligible binding in a block, in statement order;
//!   `Eligible::DecideEligible` pairs the binding with its reading site.
//! - `Paren::Need`: whether an initialiser must be parenthesised as an operand.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Candidate;

pub mod Collect;

pub mod Eligible;

pub mod Paren;
