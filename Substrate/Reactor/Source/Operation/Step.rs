//! # Reactor::Operation::Step: why one attempt stopped waiting
//!
//! ## Contract
//!
//! - `Settled(result)` MUST carry the attempt future's own result.
//! - `Cancelled` MUST mean the cancellation signal fired first.
//! - `TimedOut` MUST mean the operation deadline elapsed first.
//!
//! ## Limits
//!
//! - Internal to the attempt loop; never exposed.

/// Why one attempt stopped waiting.
pub(super) enum Step<T, E> {

	/// The attempt produced a result.
	Settled(Result<T, E>),

	/// Cancellation was signalled.
	Cancelled,

	/// The deadline elapsed.
	TimedOut,
}
