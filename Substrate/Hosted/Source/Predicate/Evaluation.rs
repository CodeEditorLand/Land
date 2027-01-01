//! # Hosted::Predicate::Evaluation: the three answers a predicate can give
//!
//! ## Contract
//!
//! - `PredicateEvaluationEnum`: `True` accepts the method, `False` rejects it and `Unknown` means
//!   part of the predicate could not be read.
//! - `MUST` keep `Unknown` distinct from `False`.
//! - Refuses a boolean collapse: no variant turns `Unknown` into `False`
//!   (mechanism: three-variant `enum`).
//!
//! ## Limits
//!
//! - Carries no reason or source text for `Unknown`.

/// The answer an evaluation can give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredicateEvaluationEnum {

	/// The predicate accepts the method.
	True,

	/// The predicate rejects the method.
	False,

	/// A part of the predicate could not be read, so neither answer is proven.
	Unknown,
}
