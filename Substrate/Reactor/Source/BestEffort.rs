//! # Reactor::BestEffort: compatibility re-export of Hosted::Execution::BestEffort
//!
//! ## Contract
//!
//! - The predictable-degradation vocabulary, bounded retry helper, skip helper
//!   and counters are owned by `Hosted::Execution::BestEffort`; this module
//!   re-exports them unchanged so existing `Reactor::BestEffort::*` callers
//!   keep resolving.
//! - `MUST NOT` define a second implementation here; edit the Hosted owner.
//!
//! ## Limits
//!
//! - A pure re-export surface; nothing is scheduled or stored here.

pub use Hosted::Execution::BestEffort::{
	Attempt,
	Attempted,
	Metrics,
	Outcome,
	OutcomeKind,
	RetryPolicy,
	Retryable,
	Skip,
};
