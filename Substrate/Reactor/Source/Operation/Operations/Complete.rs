//! # Reactor::Operation::Operations::Complete: deliver an external outcome by key
//!
//! ## Contract
//!
//! - `complete(key, outcome)` MUST claim the live operation addressed by `key`,
//!   fire its cancellation signal (so a still-running task drops its future and
//!   exits), reply the outcome to the caller, advance the matching counter and
//!   route one `Completion { key, outcome }` to the proactor; it MUST return
//!   `CompletionStatus::Delivered`.
//! - For a stale key (already settled, cancelled, or reused with a newer
//!   generation) it MUST return `CompletionStatus::Stale`, MUST NOT reply,
//!   route or alias the new occupant, and MUST increment `stale_completions`
//!   when `outcome.is_result()`.
//!
//! ## Limits
//!
//! - Awaits completion-mailbox capacity when the mailbox is full; the reply and
//!   slot removal have already happened by then.
//! - Intended for operations completed by an external source rather than by
//!   their spawned future; whichever settlement claims the key first wins.

use super::{
	super::{CompletionStatus, Outcome, Settle_Impl},
	Operations,
};

use crate::RequestKey;

impl<T, E> Operations<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

{

	/// Deliver an externally produced outcome for `key`.
	pub async fn complete(
		&self,

		key:RequestKey,

		outcome:Outcome<T, E>,
	) -> CompletionStatus {
		Settle_Impl::settle(&self.inner, key, outcome).await
	}
}
