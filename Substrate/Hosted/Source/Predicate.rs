//! # Hosted::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## Contract
//!
//! - `HostedPredicateEnum`: recursive predicate form with `Exact`, `Prefix`,
//!   `Suffix`, `All`, `Any`, `Not` and `Unsupported`; emitted from a
//!   dispatcher's own source.
//! - `MUST` keep `All` and `Any` structure; they accept different sets.
//! - `MUST NOT` add a default accepting variant; an unreadable condition is
//!   represented as `Unsupported`.
//! - `Evaluation::PredicateEvaluationEnum`: the three answers (`True`, `False`,
//!   `Unknown`) with `Unknown` kept distinct from `False`.
//! - `Evaluate::Fn(&Enum, &str) -> Evaluation::PredicateEvaluationEnum`:
//!   evaluates one form against one method name.
//!
//! ## Limits
//!
//! - Does not classify arbitrary conditions; they stay `Unsupported` with their
//!   source text.
//! - Does not resolve a runtime condition; anything outside the grammar is
//!   `Unknown`.
//!
//! Because: Mountain and Lower both carried the same predicate grammar and
//! evaluator; one owner keeps the three-valued answer from drifting.

/// One form a domain's `Matches` accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostedPredicateEnum {
	/// One exact method name.
	Exact(String),

	/// Every method starting with this text.
	Prefix(String),

	/// Every method ending with this text.
	Suffix(String),

	/// Every form must hold.
	All(Vec<HostedPredicateEnum>),

	/// At least one form must hold.
	Any(Vec<HostedPredicateEnum>),

	/// The form must not hold.
	Not(Box<HostedPredicateEnum>),

	/// A condition this vocabulary does not classify, with its source text.
	Unsupported(String),
}

pub mod Evaluate;

pub mod Evaluation;
