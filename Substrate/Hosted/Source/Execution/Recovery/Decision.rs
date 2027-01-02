//! # Hosted::Execution::Recovery::Decision::Decision: the pure recovery decision engine
//!
//! ## Contract
//!
//! - `Decide(Policy, Failure, Attempts_Used, Remaining, Seed)` MUST be total
//!   and side-effect free.
//! - Cancellation MUST always return `Action::Refuse` with no delay and the
//!   canonical cancelled code.
//! - A non-`Retry` policy action MUST return that action with no delay.
//! - A `Retry` policy MUST return `Action::Retry` with the policy's jittered
//!   delay only when `Should_Retry` holds and the delay is strictly smaller
//!   than `Remaining`; otherwise it MUST return the policy's `Exhausted` action
//!   with no delay.
//! - `Diagnostic_Code` MUST be the failure class's canonical code when it has
//!   one and the policy's diagnostic code otherwise.
//! - `Retry_Available` MUST be true exactly when `Action` is `Retry` and
//!   `Delay` is `Some`.
//!
//! ## Limits
//!
//! - Pure decision only: no clock, sleep, attempt or counter mutation.

use std::time::Duration;

use super::{Action::Action, Failure_Class::Failure_Class, Policy::Policy};

/// One pure recovery decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
	/// Recovery action to take.
	pub Action: Action,

	/// Bounded jittered delay before the next attempt, when `Action` is
	/// `Retry`.
	pub Delay: Option<Duration>,

	/// Stable taxonomy code to report for this decision.
	pub Diagnostic_Code: &'static str,

	/// Attempts already spent when the decision was made.
	pub Attempts_Used: u32,

	/// Whether another attempt is available.
	pub Retry_Available: bool,
}

/// Decide the recovery action for one failed attempt.
pub fn Decide(
	Policy: &Policy,

	Failure: Failure_Class,

	Attempts_Used: u32,

	Remaining: Duration,

	Seed: u64,
) -> Decision {
	let Code = Failure.Diagnostic_Code().unwrap_or(Policy.Diagnostic_Code);

	if Failure == Failure_Class::Cancelled {
		return Decision {
			Action: Action::Refuse,

			Delay: None,

			Diagnostic_Code: Code,

			Attempts_Used,

			Retry_Available: false,
		};
	}

	if Policy.Action != Action::Retry {
		return Decision {
			Action: Policy.Action,

			Delay: None,

			Diagnostic_Code: Code,

			Attempts_Used,

			Retry_Available: false,
		};
	}

	if Policy.Should_Retry(Failure, Attempts_Used) {
		let Delay = Policy.Delay(Attempts_Used, Seed);

		if Delay < Remaining {
			return Decision {
				Action: Action::Retry,

				Delay: Some(Delay),

				Diagnostic_Code: Code,

				Attempts_Used,

				Retry_Available: true,
			};
		}
	}

	Decision {
		Action: Policy.Exhausted,

		Delay: None,

		Diagnostic_Code: Code,

		Attempts_Used,

		Retry_Available: false,
	}
}
