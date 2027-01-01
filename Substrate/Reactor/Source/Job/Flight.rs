//! # Reactor::Job::Flight: one live flight and every caller coalesced onto it
//!
//! ## Contract
//!
//! - `op` MUST be the generational `RequestKey` of the admitted operation;
//!   `generation` MUST be the session generation the flight was admitted under.
//! - `token` MUST be the cooperative cancellation token passed to the job
//!   factory; `waiters` MUST hold every coalesced caller's reply channel.
//!
//! ## Limits
//!
//! - Owned only by the single-owner session's in-flight table; removed on
//!   settlement or supersession. A reply send to a dropped waiter is ignored
//!   without skipping the state transition.

use tokio::sync::oneshot;

use super::{CancelToken_Impl::CancelToken, JobError_Impl::JobError};
use crate::RequestKey;

/// One live flight plus every caller coalesced onto it.
pub(super) struct Flight<T, E> {
	/// Generational key of the admitted operation.
	pub(super) op: RequestKey,

	/// Session generation the flight was admitted under.
	pub(super) generation: u64,

	/// Cooperative cancellation token passed to the job factory.
	pub(super) token: CancelToken,

	/// Reply channels of every caller coalesced onto this flight.
	pub(super) waiters: Vec<oneshot::Sender<Result<T, JobError<E>>>>,
}
