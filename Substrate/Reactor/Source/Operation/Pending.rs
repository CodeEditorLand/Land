//! # Reactor::Operation::Pending: one in-flight operation's shared control state
//!
//! ## Contract
//!
//! - `cancel` MUST be the watch sender whose `true` value wakes the operation
//!   task so it drops its future and exits.
//! - `reply` MUST be the oneshot sender taken by whichever settlement claims
//!   the key; only one settlement can claim it because the slab removal is
//!   atomic under the registry lock.
//!
//! ## Limits
//!
//! - Lives only in the runtime's `Registry`; removed on settlement and never
//!   retained after the operation ends.

use tokio::sync::{oneshot, watch};

use super::OperationError;

/// The runtime's record for one in-flight operation.
pub(super) struct Pending<T, E> {

	/// Cancellation signal; sending `true` wakes the operation task.
	pub(super) cancel:watch::Sender<bool>,

	/// The caller's reply slot, taken by the settlement that claims the key.
	pub(super) reply:oneshot::Sender<Result<T, OperationError<E>>>,
}
