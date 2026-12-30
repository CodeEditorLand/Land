//! # Reactor::Port::Close: refuse further sends from this port and its clones
//!
//! ## Contract
//!
//! - `close()` MUST mark this port and every clone closed so later `send` and
//!   `try_send` calls fail with `Closed(value)`.
//!
//! ## Limits
//!
//! - The receiving half is not closed; queued values remain receivable and the
//!   receiver ends once every `Port` clone is dropped.

impl<T> super::Port<T> {

	/// Mark this port and its clones closed to further sends.
	pub fn close(&self) {
		self.closed.store(true, std::sync::atomic::Ordering::Release);
	}
}
