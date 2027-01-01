//! # Reactor::Job::Record: one bounded outcome-ledger row
//!
//! ## Contract
//!
//! - `key` MUST be `Some` when the row belongs to a logical key (`Started`
//!   settlement, `Invalidated`, `Rejected`) and `None` for a `Stale` completion
//!   whose logical key is no longer known.
//! - `op` MUST be `Some` when an operation was admitted (`Started` settlement,
//!   `Invalidated`, `Stale`) and `None` for a `Rejected` submission.
//! - `generation` MUST be the generation the row belongs to: the flight's
//!   admission generation for settled or invalidated flights, and the current
//!   generation for `Stale` or `Rejected` rows.
//! - `kind` MUST be the closed `RecordKind`; `cause` MUST refine it with the
//!   closed `RecordCause` (including `Superseded` versus `Shutdown`); `error`
//!   MUST be `Some` exactly for `Failed` rows (`Failed`/`Degraded` job errors)
//!   so a domain projection can format its own message.
//!
//! ## Limits
//!
//! - Rows carry the typed job error `E`, never the success value `T`; a row
//!   with `ledger_rejected` disabled is not appended for refused submissions.

use super::{RecordCause_Impl::RecordCause, RecordKind_Impl::RecordKind};
use crate::RequestKey;

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record<K, E = ()> {
	/// Logical single-flight key, when one is known.
	pub key: Option<K>,

	/// Generational operation key, when an operation was admitted.
	pub op: Option<RequestKey>,

	/// Session generation the row belongs to.
	pub generation: u64,

	/// Closed outcome kind of the row.
	pub kind: RecordKind,

	/// Closed cause refining `kind`.
	pub cause: RecordCause,

	/// The job error for `Failed` rows; `None` for every other row.
	pub error: Option<E>,
}
