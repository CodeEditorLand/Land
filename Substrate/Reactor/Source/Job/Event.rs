//! # Reactor::Job::Event: typed transition events emitted through the outbox
//!
//! ## Contract
//!
//! - Events MUST describe only transitions of the broker: `Started`,
//!   `Coalesced`, `Settled`, `Stale`, `Rejected`, `Invalidated` and `Shutdown`.
//! - `Rejected` MUST carry the refusal reason (`Overloaded` or `Closed`).
//! - `Settled` MUST carry the closed `RecordKind`, the refining `RecordCause`
//!   and the job error `Some` exactly for failed settlements, so a domain
//!   projection can format its own message.
//! - Events MUST reach the sink in outbox order, after the state transition
//!   that produced them has been applied and published.
//!
//! ## Limits
//!
//! - Events are in-process only and carry no wall-clock stamps; payloads are
//!   the logical key, the generational operation key, the generation, the
//!   closed record kind/cause and the optional job error.

use super::{RecordCause_Impl::RecordCause, RecordKind_Impl::RecordKind};
use crate::RequestKey;

/// Why a submission was refused before admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectReason {
	/// Every in-flight permit was held.
	Overloaded,

	/// The broker was already closed or shutting down.
	Closed,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<K, E = ()> {
	/// A new flight was admitted under a fresh generational operation key.
	Started { key: K, op: RequestKey, generation: u64 },

	/// A duplicate request joined the live flight for its key.
	Coalesced { key: K, op: RequestKey },

	/// A flight settled with its final record kind, cause and optional error.
	Settled {
		key: K,

		op: RequestKey,

		kind: RecordKind,

		cause: RecordCause,

		error: Option<E>,
	},

	/// A completion arrived for an operation key or generation no longer live.
	Stale { op: RequestKey },

	/// A submission was refused before admission.
	Rejected { key: K, reason: RejectReason },

	/// Every live flight was superseded by `invalidate`.
	Invalidated { generation: u64, superseded: usize },

	/// The broker shut down after superseding its live flights.
	Shutdown { cancelled: usize },
}
