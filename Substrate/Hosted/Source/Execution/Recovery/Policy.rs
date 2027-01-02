//! # Hosted::Execution::Recovery::Policy::Policy: the resolved recovery policy for one operation class
//!
//! ## Contract
//!
//! - `Resolve(Class)` MUST find exactly one row in `Policies` and return the
//!   resolved policy with `Budget = Hosted::Backoff::Policy::Policy::Resolve`
//!   of the row's shared backoff class.
//! - `Should_Retry(Failure, Attempts_Used)` MUST be true only when the action
//!   is `Retry`, retryability is `Retryable`, attempts remain under the shared
//!   budget, the failure class is retryable and the idempotency class allows
//!   replay of that failure.
//! - `Delay(Failed_Attempt, Seed)` MUST clamp the attempt to at least one, read
//!   the shared exponential backoff for that failed attempt and apply the
//!   policy jitter; it MUST never panic or exceed the shared backoff maximum.
//!
//! ## Limits
//!
//! - A value type; `Decide` owns the pure decision and callers own timing and
//!   execution.

use std::time::Duration;

use super::{
	Action::Action,
	Failure_Class::Failure_Class,
	Idempotency::Idempotency,
	Jitter::Jitter,
	OperationClass::OperationClass,
	Policies::Policies,
	Retryability::Retryability,
};
use crate::Backoff::Policy::Policy as Backoff_Policy;

/// One resolved recovery policy for an operation class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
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

	/// Shared backoff budget, timeout and attempt ceilings.
	pub Budget: Backoff_Policy,

	/// Jitter applied to the bounded backoff delay.
	pub Jitter: Jitter,

	/// Stable taxonomy code reported with the decision.
	pub Diagnostic_Code: &'static str,

	/// Documented fallback route; empty when the class has none.
	pub Fallback_Route: &'static str,
}

impl Policy {
	/// Resolve the one authored policy for `Class`.
	pub fn Resolve(Class: OperationClass) -> Self {
		let Row = Policies.iter().find(|Each| Each.Class == Class).expect(
			"every recovery operation class has one authored policy row",
		);

		Self {
			Class: Row.Class,

			Action: Row.Action,

			Exhausted: Row.Exhausted,

			Retryability: Row.Retryability,

			Idempotency: Row.Idempotency,

			Budget: Backoff_Policy::Resolve(Row.Backoff_Class),

			Jitter: Row.Jitter,

			Diagnostic_Code: Row.Diagnostic_Code,

			Fallback_Route: Row.Fallback_Route,
		}
	}

	/// The shared attempt ceiling including the first attempt.
	pub fn Max_Attempts(&self) -> u32 { self.Budget.MaxAttempts }

	/// The shared exponential backoff after the 1-based failed attempt.
	pub fn Backoff(&self, Failed_Attempt: u32) -> Duration {
		self.Budget.Backoff(Failed_Attempt.max(1))
	}

	/// The jittered delay after the 1-based failed attempt.
	pub fn Delay(&self, Failed_Attempt: u32, Seed: u64) -> Duration {
		let Attempt = Failed_Attempt.max(1);

		self.Jitter.Apply(self.Budget.Backoff(Attempt), Attempt, Seed)
	}

	/// Whether another attempt is allowed for `Failure` after
	/// `Attempts_Used` attempts.
	pub fn Should_Retry(
		&self,

		Failure: Failure_Class,

		Attempts_Used: u32,
	) -> bool {
		self.Action == Action::Retry
			&& self.Retryability == Retryability::Retryable
			&& Attempts_Used < self.Budget.MaxAttempts
			&& Failure.is_retryable()
			&& self.Idempotency.allows_replay(Failure)
	}
}
