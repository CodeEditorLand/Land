//! # Hosted::Execution::BestEffort::Retryable::Retryable: error classification for bounded retry
//!
//! ## Contract
//!
//! - `is_retryable(&self) -> bool` MUST answer whether another attempt could
//!   succeed without changing the request.
//! - The `std::io::Error` implementation MUST treat `TimedOut`, `Interrupted`,
//!   `WouldBlock`, `ConnectionReset`, `ConnectionAborted`, `BrokenPipe` and
//!   `UnexpectedEof` as retryable and every other kind as permanent.
//!
//! ## Limits
//!
//! - A classification only; the retry bound and backoff belong to
//!   `RetryPolicy`, and the caller decides whether a retry could duplicate a
//!   side effect.

/// Classification of an error as retryable or permanent.
pub trait Retryable {
	/// Whether another attempt could succeed.
	fn is_retryable(&self) -> bool;
}

impl Retryable for std::io::Error {
	fn is_retryable(&self) -> bool {
		matches!(
			self.kind(),
			std::io::ErrorKind::TimedOut
				| std::io::ErrorKind::Interrupted
				| std::io::ErrorKind::WouldBlock
				| std::io::ErrorKind::ConnectionReset
				| std::io::ErrorKind::ConnectionAborted
				| std::io::ErrorKind::BrokenPipe
				| std::io::ErrorKind::UnexpectedEof
		)
	}
}
