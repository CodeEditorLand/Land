//! # Reactor::Operation::Pending: one in-flight operation's shared control state
//!
//! ## Contract
//!
//! - `cancel` MUST be the shared `Hosted::Time::Scope::Scope` handle whose
//!   cancellation wakes the operation task so it drops its future and exits.
//! - `reply` MUST be the oneshot sender taken by whichever settlement claims
//!   the key; only one settlement can claim it because the slab removal is
//!   atomic under the registry lock.
//!
//! ## Limits
//!
//! - Lives only in the runtime's `Registry`; removed on settlement and never
//!   retained after the operation ends.

use tokio::sync::oneshot;
use Hosted::Time::Scope::Scope as Cancellation;

use super::OperationError;

/// The runtime's record for one in-flight operation.
pub(super) struct Pending<T, E> {
	/// Cancellation scope handle; cancelling it wakes the operation task.
	pub(super) cancel: Cancellation,

	/// The caller's reply slot, taken by the settlement that claims the key.
	pub(super) reply: oneshot::Sender<Result<T, OperationError<E>>>,
}
