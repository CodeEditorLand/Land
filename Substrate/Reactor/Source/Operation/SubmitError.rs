//! # Reactor::Operation::SubmitError: why an operation was not admitted
//!
//! ## Contract
//!
//! - `Overloaded` MUST be returned by `try_submit` / `try_submit_with` when
//!   every in-flight permit is taken; it MUST carry the unstarted future or
//!   factory back to the caller.
//! - `Closed` MUST be returned when the proactor's completion mailbox is
//!   closed; it MUST carry the unstarted future or factory back.
//! - `Debug` MUST be implemented without requiring the payload to be `Debug`.
//!
//! ## Limits
//!
//! - A refused operation never ran, never took a slab slot and was never
//!   counted as submitted; overload refusals increment `rejected`.

/// Why an operation could not be admitted to the runtime.
pub enum SubmitError<F> {

	/// Every in-flight permit was taken; the unstarted operation is returned.
	Overloaded(F),

	/// The proactor's completion mailbox is closed; the unstarted operation
	/// is returned.
	Closed(F),
}

impl<F> SubmitError<F> {

	/// Recover the unstarted future or factory.
	pub fn into_inner(self) -> F {
		match self {
			Self::Overloaded(operation) | Self::Closed(operation) => operation,
		}
	}

	/// Whether admission was refused because the in-flight bound was reached.
	pub fn is_overloaded(&self) -> bool { matches!(self, Self::Overloaded(_)) }

	/// Whether admission was refused because the mailbox is closed.
	pub fn is_closed(&self) -> bool { matches!(self, Self::Closed(_)) }
}

impl<F> std::fmt::Debug for SubmitError<F> {

	fn fmt(&self, formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Overloaded(_) => {
				formatter.write_str("SubmitError::Overloaded")
			},

			Self::Closed(_) => formatter.write_str("SubmitError::Closed"),
		}
	}
}
