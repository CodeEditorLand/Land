//! # S2::Family: the S2 row families
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Family/Cell.rs"]
pub mod Cell;

#[path = "Family/Flow.rs"]
pub mod Flow;

#[path = "Family/Invocation.rs"]
pub mod Invocation;

#[path = "Family/Link.rs"]
pub mod Link;

#[path = "Family/Policy.rs"]
pub mod Policy;

#[path = "Family/Sequence.rs"]
pub mod Sequence;

#[path = "Family/Shape.rs"]
pub mod Shape;
