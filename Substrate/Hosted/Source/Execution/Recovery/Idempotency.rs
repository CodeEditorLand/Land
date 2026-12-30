//! # Hosted::Execution::Recovery::Idempotency: whether a failure may be replayed
//!
//! ## Contract
//!
//! - `Idempotency` MUST distinguish `Idempotent` from `Not_Idempotent`.
//! - `allows_replay(Failure)` MUST allow `Not_Committed` for every policy (the
//!   request never landed), allow `Transient`, `Timeout` and `Overloaded` only
//!   for `Idempotent`, and refuse cancellation, permanent and internal failures
//!   for every policy.
//!
//! ## Limits
//!
//! - A policy property; the caller that knows a request never started must
//!   classify it as `Failure_Class::Not_Committed` to permit replay on a
//!   non-idempotent operation.

use super::Failure_Class;

/// Whether replaying a failed operation can duplicate its effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Idempotency {

	/// Replaying the operation cannot duplicate an effect.
	Idempotent,

	/// Replaying the operation could apply its effect twice.
	Not_Idempotent,
}

impl Idempotency {

	/// Every idempotency class in declaration order.
	pub const ALL:[Self; 2] = [Self::Idempotent, Self::Not_Idempotent];

	/// The lowercase label of this idempotency class.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Idempotent => "idempotent",

			Self::Not_Idempotent => "not-idempotent",
		}
	}

	/// Whether replaying after `Failure` is safe for this idempotency class.
	pub const fn allows_replay(self, Failure:Failure_Class) -> bool {
		match Failure {
			Failure_Class::Not_Committed => true,

			Failure_Class::Transient
			| Failure_Class::Timeout
			| Failure_Class::Overloaded => {
				matches!(self, Self::Idempotent)
			},

			Failure_Class::Cancelled
			| Failure_Class::Permanent
			| Failure_Class::Internal => false,
		}
	}
}
