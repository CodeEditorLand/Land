//! # Composite::Predicate: pure predicates over string values
//!
//! ## Contract
//!
//! - `Predicate` is the trait; `Equals`, `Contains`, `Starts_With`,
//!   `Ends_With`, `Matches` and the combinators are pure.
//!
//! ## Limits
//!
//! - No I/O; matching is the fixed implementation.

pub mod Contract;

pub mod Match;

pub mod Compose;
