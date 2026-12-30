//! # Reactor::Operation::Step: why one attempt stopped waiting
//!
//! ## Contract
//!
//! - `Settled(result)` MUST carry the attempt future's own result.
//! - `Cancelled` MUST mean the cancellation signal fired first.
//! - `TimedOut` MUST mean the operation deadline elapsed first.
//! - `Panicked` MUST mean the attempt factory or future unwound and was
//!   contained at the attempt boundary.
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

	/// The attempt factory or future panicked and was contained.
	Panicked,
}
