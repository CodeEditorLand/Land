//! # Eliminate::Transform::Decide::Eligible: the bindings a block may inline
//!
//! ## Contract
//!
//! - `DecideEligible`: one eligible binding (`Candidate`) and the `Site` index
//!   of the statement that reads it, relative to the statements after the
//!   binding.
//! - `Fn::Fn(Block:&Block, Options:&Contract::Options::ContractOptionsRow) ->
//!   Vec<Struct>`: every eligible binding in `Block`, in statement order.
//! - `MUST` accept a binding only when `Analyze::Safe::Fn::Fn` passes,
//!   `Analyze::Count::Fn` reports exactly one read, a loop read has a literal
//!   initialiser (or a crossable one whose free names are unused after the
//!   declaration), a closure read has a literal or bare-path initialiser (or
//!   the same unused crossable one), a non-movable initialiser
//!   (`Analyze::Safe::Movable::Fn`) sits in the statement immediately after the
//!   binding, `Analyze::Live::Fn::Fn` and `Analyze::Live::AtUse::Fn` pass, and
//!   `Locate::Find::Fn` plus `Analyze::Splice::Fn` accept the read (mechanism:
//!   `continue` guards).
//! - `MUST` keep an impure initialiser out of a macro token stream unless the
//!   macro is an expression macro, out of a borrow that escapes the statement,
//!   and out of any position that is not evaluated before earlier effects;
//!   `Analyze::Splice` owns those refusals.
//!
//! ## Limits
//!
//! - Does not rewrite anything; `Apply::Rewrite` and `Apply::PreservePass`
//!   apply the decision.
//! - Does not check whether the read sits in a borrowing position; that is
//!   `Analyze::Splice`'s question over `Locate::Find`'s answer.
//! - Does not search for a second read; any count other than one refuses the
//!   binding.
//!
//! Because: the AST rewriter and the byte-preserving splice must inline the
//! same set, so the decision is stated once.

/// One binding that passed every predicate and the statement that reads it.
#[derive(Debug, Clone)]
pub struct DecideEligible {
	/// The binding: its name, statement index and cloned initialiser.
	pub Candidate: Candidate::DecideCandidate,

	/// The index of the reading statement, relative to the statements after
	/// the binding.
	pub Site: usize,
}

pub mod Fn;

use super::Candidate;
