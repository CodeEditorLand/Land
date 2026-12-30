//! # Reactor::BytePortReceiver::Drop: close the byte budget with the receiver
//!
//! ## Contract
//!
//! - Dropping the receiver MUST close the shared byte budget so every sender
//!   waiting for bytes wakes and returns `Closed(value)` instead of hanging on
//!   a budget that no one will ever release.
//!
//! ## Limits
//!
//! - Closing the budget does not await or join senders; they observe closure on
//!   their next poll.

impl<T> std::ops::Drop for super::BytePortReceiver<T> {

	fn drop(&mut self) { self.bytes.close(); }
}
