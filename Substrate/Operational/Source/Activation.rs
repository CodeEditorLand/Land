//! # Operational::Activation: cues, guards, invocations and receipts
//!
//! ## Contract
//!
//! - Four machines MUST cover the activation vocabulary: `Cue::Struct`,
//!   `Guard::Struct`, `Activation::Struct`, `Invocation::Struct` and
//!   `Receipt::Struct` are canonical Container rows; an `Activation::Struct`
//!   MUST carry a `Reason::Enum`.
//! - An illegal transition MUST be refused, returning the refused edge.
//!
//! ## Limits
//!
//! - One small state machine and one receipt shape shared by build and runtime.
//! - No boolean activation flag inside an Element.
//! - A receipt without an outcome: `Receipt::Struct` requires `Outcome::Enum`.
//! - A runtime registry: these are plain values, not a global dispatcher.
//!
//! ## Categories
//!
//! - `Lifecycle` groups the activation vocabulary and state machine:
//!   `Activation`, `Cue`, `Guard`, `Machine`, `Reason` and `State`.
//! - `Receipts` groups the invocation and receipt shapes: `Invocation`,
//!   `Outcome` and `Receipt`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Activation::<Child>`) remains valid.

pub mod Lifecycle;

pub mod Receipts;

pub use Lifecycle::*;

pub use Receipts::*;
