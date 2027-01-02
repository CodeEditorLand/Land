//! # Hosted::Execution::Recovery::Policy_Row::Policy_Row: one authored recovery policy row
//!
//! ## Contract
//!
//! - `Policy_Row` MUST carry the class, primary action, exhausted action,
//!   retryability, idempotency, shared backoff class, jitter mode, diagnostic
//!   code and optional fallback route.
//! - `Backoff_Class` MUST name a `Hosted::Backoff::Policy::OperationClass` row;
//!   `Policy::Resolve` reads that class's ceiling instead of duplicating any
//!   budget number here.
//! - `Diagnostic_Code` MUST name a `Hosted::ErrorTaxonomy::Entry::Table::Const`
//!   code and `Fallback_Route` MUST be empty unless the action is `Fallback` or
//!   the exhausted action is `Fallback`.
//!
//! ## Limits
//!
//! - A const row; it holds no resolved budget until `Policy::Resolve`.

use super::{Action::Action, Idempotency::Idempotency, Jitter::Jitter, OperationClass::OperationClass, Retryability::Retryability};
use crate::Backoff::Policy::OperationClass as Backoff_Class;

/// One authored recovery policy for an operation class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy_Row {
	/// Operation family that owns this policy.
	pub Class: OperationClass,

	/// Recovery action for a failure.
	pub Action: Action,

	/// Recovery action when retry is unavailable or exhausted.
	pub Exhausted: Action,

	/// Whether this class permits automatic retries at all.
	pub Retryability: Retryability,

	/// Whether replaying a failed operation can duplicate its effect.
	pub Idempotency: Idempotency,

	/// Shared backoff operation class whose ceilings bound this policy.
	pub Backoff_Class: Backoff_Class,

	/// Jitter applied to the bounded backoff delay.
	pub Jitter: Jitter,

	/// Stable taxonomy code reported with the decision.
	pub Diagnostic_Code: &'static str,

	/// Documented fallback route; empty when the class has none.
	pub Fallback_Route: &'static str,
}
