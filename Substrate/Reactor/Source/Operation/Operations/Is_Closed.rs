//! # Reactor::Operation::Operations::Is_Closed: report whether the mailbox is closed
//!
//! ## Contract
//!
//! - `is_closed()` MUST report whether the proactor's completion mailbox is
//!   closed (its receiving half is gone), in which case admission refuses with
//!   `SubmitError::Closed`.
//!
//! ## Limits
//!
//! - The mailbox may close between the check and the send; a completion whose
//!   mailbox closed after settlement is dropped silently while the caller still
//!   receives its reply and the counters still advance.

use super::Operations;

impl<T, E> Operations<T, E> {

	/// Whether the completion mailbox refuses new completions.
	pub fn is_closed(&self) -> bool { self.inner.mailbox.is_closed() }
}
