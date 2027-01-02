//! # Reactor::Job: keyed single-flight job coordination over Actor::Proactor
//!
//! ## Contract
//!
//! - `start(options, sink)` MUST spawn one single-owner session actor on the
//!   current Tokio runtime over a bounded command mailbox (`options.capacity`)
//!   and one forwarding completion proactor over a bounded completion mailbox
//!   (`options.completion_capacity`), wire an `Operation::Operations` runtime
//!   with `options.max_in_flight` permits, publish the initial `Snapshot`
//!   through `Latest`, and return the cloneable `Handle` plus the session
//!   task's `JoinHandle`.
//! - `Handle::submit(key, job)` MUST coalesce a request onto the live flight
//!   for `key` (sharing its single reply), or admit one new flight: acquire a
//!   permit without waiting, register the job under a fresh generational
//!   `RequestKey`, bound the whole job by `options.timeout`, and pass a
//!   cooperative `CancelToken` to the job factory. When every permit is held or
//!   the session is closed it MUST refuse immediately with
//!   `JobError::Overloaded` or `JobError::Closed` and MUST NOT invoke the
//!   factory.
//! - Every admitted flight MUST settle exactly once: its job result
//!   (`Completed` / `Failed` / `Degraded`), its deadline (`TimedOut`),
//!   cancellation (`Cancelled`), or supersession by `invalidate` / `shutdown`
//!   (`Superseded` / `Shutdown`). Settlement removes the flight, replies to
//!   every coalesced waiter, updates counters and the bounded ledger, emits one
//!   `Event::Settled`, and publishes a new `Snapshot`.
//! - `invalidate` MUST bump the session generation, supersede every live flight
//!   with `JobError::Superseded`, cancel its operation and cooperative token,
//!   record `RecordKind::Invalidated`, and emit `Event::Invalidated`. A
//!   completion whose operation key is unknown or whose flight generation no
//!   longer matches MUST be recorded `Stale` and never applied.
//! - `cancel` / `cancel_key` / `cancel_all` MUST cancel live operations; the
//!   cancelled flight settles `Cancelled` through the normal completion path.
//! - Dropping the last `Handle` MUST send `Command::Shutdown`: the session
//!   marks itself closed, bumps the generation, supersedes live flights with
//!   `JobError::Shutdown`, drops the `Operations` runtime, aborts the
//!   forwarding proactor, releases its stored self-handle, emits
//!   `Event::Shutdown` and publishes the closed snapshot; the session task then
//!   drains and ends.
//! - The ledger MUST be a `Ring` bounded by `options.ledger` (oldest evicted,
//!   evictions counted in `Snapshot::ledger_dropped`); counters MUST be
//!   cumulative and monotonic; every state transition MUST publish a fresh
//!   immutable `Snapshot` through `Latest`. Each row MUST carry the closed
//!   `RecordKind`, the refining `RecordCause` (distinguishing `Superseded` from
//!   `Shutdown`) and `error: Some(E)` exactly for failed rows; `Event::Settled`
//!   MUST carry the same cause and optional error. A refused submission MUST
//!   always count `rejected` and emit `Event::Rejected`, and MUST append a
//!   `Rejected` row only when `options.ledger_rejected` is true.
//!
//! ## Limits
//!
//! - `K` must be `Clone + Eq + Hash + Send + Sync + 'static`; `T` must be
//!   `Clone + Send + 'static` and `E` must be `Clone + Send + Sync + 'static`
//!   because a settled result is cloned to every coalesced waiter, the outcome
//!   reaches the proactor and ledger/event rows carry the optional job error.
//!   Wrap large payloads in `Arc`.
//! - `start` and the admitting or cancelling `Handle` methods that spawn
//!   require a Tokio runtime context; `snapshot`, `subscribe` and `is_closed`
//!   need none. Dropping the last `Handle` outside a runtime uses `try_send`
//!   for `Shutdown` (best effort, mirroring `Actor::ReactorHandle`).
//! - No waiting queue is kept: admission is permit-bounded and refuses
//!   immediately (`Overloaded`) when every permit is held. Waiting for capacity
//!   is the caller's responsibility. The command mailbox and completion mailbox
//!   are bounded (`1..=4096`); `max_in_flight` is clamped `1..=64`; `ledger` is
//!   clamped `0..=1024`; `timeout` is one total deadline per flight and a zero
//!   timeout settles `TimedOut` without polling the job.
//! - Cancellation is cooperative: `CancelToken` is a compatibility view over
//!   the one `Hosted::Time::Scope::Scope` owner and is set when the admitted job
//!   future is dropped (cancellation, timeout, supersession or runtime
//!   teardown); supersession carries `Cancel_Reason::Superseded`, shutdown
//!   carries `Cancel_Reason::Shutdown`, and `reason()` reports the typed cause.
//!   A job that never yields cannot be preempted; CPU-bound or blocking work
//!   must poll `CancelToken::is_cancelled` itself (for example from a
//!   `spawn_blocking` worker).
//! - Dropping a caller's `submit` future only drops that caller's reply; the
//!   flight keeps running for its other waiters and the session. Use `cancel`,
//!   `cancel_key` or `cancel_all` to stop work.
//! - Settled results are not cached: a new `submit` after settlement starts a
//!   new flight even for the same key.
//! - Events and snapshots are in-process only and carry no wall-clock stamps;
//!   the ledger retains the newest `options.ledger` rows oldest-first.
//! - `Job` is not feature-gated: it compiles with `Reactor` itself and is
//!   callable by reactor and non-reactor (legacy) call paths alike; each caller
//!   keeps its own runtime gate and fallback.
//!
//! Because: keyed single-flight sessions in Maintain, Mountain and Air repeat
//! the same actor + forwarding proactor + `Operations` + generation + ledger +
//! `Latest` orchestration; one domain-neutral owner keeps the semantics
//! identical across Elements.

#[path = "Job/CancelToken.rs"]
mod CancelToken_Impl;

pub use CancelToken_Impl::CancelToken;

#[path = "Job/Command.rs"]
mod Command_Impl;

#[path = "Job/Counters.rs"]
mod Counters_Impl;

pub use Counters_Impl::Counters;

#[path = "Job/Event.rs"]
mod Event_Impl;

pub use Event_Impl::{Event, RejectReason};

#[path = "Job/Flight.rs"]
mod Flight_Impl;

#[path = "Job/Forward.rs"]
mod Forward_Impl;

#[path = "Job/Handle.rs"]
mod Handle_Impl;

pub use Handle_Impl::Handle;

#[path = "Job/JobError.rs"]
mod JobError_Impl;

pub use JobError_Impl::JobError;

#[path = "Job/Options.rs"]
mod Options_Impl;

pub use Options_Impl::Options;

#[path = "Job/Record.rs"]
mod Record_Impl;

pub use Record_Impl::Record;

#[path = "Job/RecordCause.rs"]
mod RecordCause_Impl;

pub use RecordCause_Impl::RecordCause;

#[path = "Job/RecordKind.rs"]
mod RecordKind_Impl;

pub use RecordKind_Impl::RecordKind;

#[path = "Job/Session.rs"]
mod Session_Impl;

#[path = "Job/Snapshot.rs"]
mod Snapshot_Impl;

pub use Snapshot_Impl::Snapshot;

#[path = "Job/Start.rs"]
mod Start_Impl;

pub use Start_Impl::start;

/// Carrier subject Kind for one job outcome-ledger record row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobRecordKind<K, E = ()> {
	Marker: std::marker::PhantomData<fn() -> (K, E)>,
}

impl<K, E> Default for JobRecordKind<K, E> {
	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}

impl<K: 'static, E: 'static> Carrier::Kind for JobRecordKind<K, E> {
	type Body = Record<K, E>;

	type Status = Carrier::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Carrier::RuleFields;

	type Origin = Carrier::OriginFields;

	type Measure = Carrier::ContainerMeasure;

	type Context = Carrier::ContextFields;

	type Link = Carrier::LinkFields;

	type Ability = Carrier::AbilityFields;

	type View = Carrier::ViewFields;

	type Store = Carrier::StoreFields;

	type Layout = Carrier::LayoutFields;

	type Wire = Carrier::WireFields;

	type Shape = Carrier::ShapeFields;

	type Channel = Carrier::Channel;

	type Facets = Carrier::NoFacets;

	const Name: &'static str = "JobRecord";
}

/// Canonical Container row carrying one job outcome-ledger record row as its
/// Body.
pub type JobRecordContainer<K, E = ()> =
	Carrier::Container<JobRecordKind<K, E>>;

/// Canonical Item-role alias for one job outcome-ledger record row Container
/// row.
pub type JobRecordNotice<K, E = ()> = Carrier::Notice<JobRecordKind<K, E>>;

impl<K: Clone + 'static, E: Clone + 'static> Record<K, E> {
	/// Wraps one job outcome-ledger record row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> JobRecordContainer<K, E> {
		JobRecordContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// Carrier subject Kind for one job broker snapshot row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobSnapshotKind<K, E = ()> {
	Marker: std::marker::PhantomData<fn() -> (K, E)>,
}

impl<K, E> Default for JobSnapshotKind<K, E> {
	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}

impl<K: 'static, E: 'static> Carrier::Kind for JobSnapshotKind<K, E> {
	type Body = Snapshot<K, E>;

	type Status = Carrier::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Carrier::RuleFields;

	type Origin = Carrier::OriginFields;

	type Measure = Carrier::ContainerMeasure;

	type Context = Carrier::ContextFields;

	type Link = Carrier::LinkFields;

	type Ability = Carrier::AbilityFields;

	type View = Carrier::ViewFields;

	type Store = Carrier::StoreFields;

	type Layout = Carrier::LayoutFields;

	type Wire = Carrier::WireFields;

	type Shape = Carrier::ShapeFields;

	type Channel = Carrier::Channel;

	type Facets = Carrier::NoFacets;

	const Name: &'static str = "JobSnapshot";
}

/// Canonical Container row carrying one job broker snapshot row as its Body.
pub type JobSnapshotContainer<K, E = ()> =
	Carrier::Container<JobSnapshotKind<K, E>>;

/// Canonical Item-role alias for one job broker snapshot row Container row.
pub type JobSnapshotNotice<K, E = ()> = Carrier::Notice<JobSnapshotKind<K, E>>;

impl<K: Clone + 'static, E: Clone + 'static> Snapshot<K, E> {
	/// Wraps one job broker snapshot row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> JobSnapshotContainer<K, E> {
		JobSnapshotContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// Carrier subject Kind for one job transition event row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobEventKind<K, E = ()> {
	Marker: std::marker::PhantomData<fn() -> (K, E)>,
}

impl<K, E> Default for JobEventKind<K, E> {
	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}

impl<K: 'static, E: 'static> Carrier::Kind for JobEventKind<K, E> {
	type Body = Event<K, E>;

	type Status = Carrier::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Carrier::RuleFields;

	type Origin = Carrier::OriginFields;

	type Measure = Carrier::ContainerMeasure;

	type Context = Carrier::ContextFields;

	type Link = Carrier::LinkFields;

	type Ability = Carrier::AbilityFields;

	type View = Carrier::ViewFields;

	type Store = Carrier::StoreFields;

	type Layout = Carrier::LayoutFields;

	type Wire = Carrier::WireFields;

	type Shape = Carrier::ShapeFields;

	type Channel = Carrier::Channel;

	type Facets = Carrier::NoFacets;

	const Name: &'static str = "JobEvent";
}

/// Canonical Container row carrying one job transition event row as its Body.
pub type JobEventContainer<K, E = ()> = Carrier::Container<JobEventKind<K, E>>;

/// Canonical Item-role alias for one job transition event row Container row.
pub type JobEventNotice<K, E = ()> = Carrier::Notice<JobEventKind<K, E>>;

impl<K: Clone + 'static, E: Clone + 'static> Event<K, E> {
	/// Wraps one job transition event row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> JobEventContainer<K, E> {
		JobEventContainer::From_Body(NoticeID.into(), self.clone())
	}
}
