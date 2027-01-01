//! # Operational::Context::Restore::Drop: restore on scope end
//!
//! ## Contract
//!
//! - `impl Drop for Restore::ContextRestore` MUST restore the previous context and draw
//!   counter.
//!
//! ## Limits
//!
//! - Writes the thread-local state only.

impl Drop for super::ContextRestore {

	fn drop(&mut self) {
		super::super::Local::Draws.with(|Cell| Cell.set(self.Draws));

		super::super::Local::Active
			.with(|Cell| *Cell.borrow_mut() = self.Previous.take());
	}
}
