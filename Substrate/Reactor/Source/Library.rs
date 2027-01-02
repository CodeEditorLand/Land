//! # Reactor: the domain-neutral shared reactor substrate
//!
//! ## Contract
//!
//! - `Ring<T>` and `ByteRing` MUST retain only the newest `capacity` items,
//!   evict oldest first and count every eviction.
//! - `Port<T>` MUST be a bounded typed port; `bounded` MUST return the port and
//!   its receiver.
//! - `BytePort<T>` MUST enforce both an item bound and a shared byte budget;
//!   `byte_bounded` MUST return the port and its receiver, sending MUST reserve
//!   the value's cost and receiving MUST release exactly that cost.
//! - `Supervisor<T>` MUST own child tasks in a Tokio `JoinSet`: spawn, await
//!   terminal exits, abort, shut down within a timeout and (for restartable
//!   children) restart after panics up to the policy bound; normal returns and
//!   cancellations MUST NOT be restarted.
//! - `Latest<T>` MUST coalesce to the newest published value and MUST accept
//!   publishes with no receivers.
//! - `Actor::Reactor` MUST run on Tokio; `Actor::spawn` MUST drain commands in
//!   FIFO batches of at most 64 and emit each batch's outbox events in order.
//!   `Actor::spawn_in` / `spawn_proactor_in` MUST run the same batching runner
//!   inside a caller-provided `tokio::task::JoinSet<()>` so a `Supervisor` can
//!   own actor task lifetimes.
//! - `Operation::Operations` MUST admit at most `max_in_flight` operations,
//!   register each under a generational `RequestKey` in a `RequestSlab`, settle
//!   each exactly once (completed, failed, degraded, timed-out, cancelled or
//!   externally completed), route one typed `Completion` to the proactor,
//!   reject stale keys after slot reuse, reclaim slots and permits on
//!   cancellation or handle drop, and count every lifecycle event.
//! - Retry delays MUST come from `AttemptPolicy::backoff_for_attempt`; the
//!   default keeps a fixed delay, and the shared
//!   `Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy` (which implements
//!   `AttemptPolicy` in `Operation`) may opt into deterministic exponential
//!   backoff computed by `Hosted::Backoff::Exponential::Fn`. Poisoned locks in
//!   this crate MUST be recovered through `Hosted::Poison::Recover::Fn`.
//! - `Job::start` MUST own one keyed single-flight job broker: coalesce
//!   duplicate requests onto a live flight and reply to every waiter, bound
//!   admissions by a permit pool (refusing overload without running the job),
//!   bound each flight by one total deadline, pass a cooperative `CancelToken`,
//!   reject stale or older-generation completions, record every transition in a
//!   bounded ledger with cumulative counters and a `Latest<Snapshot>`, support
//!   `cancel`/`cancel_key`/`cancel_all`/`invalidate`, and shut down gracefully
//!   when the last handle is dropped.
//! - `RequestSlab<T>` MUST reject stale keys after removal or slot reuse.
//! - `Scratch` MUST allocate strings and copied slices from a reset-able arena
//!   without `unsafe`.
//! - `Capability::Plan` MUST resolve a requirement to `Route::Native` only when
//!   its capability is available and otherwise to the route named by the
//!   requirement's declared `Fallback` policy.
//! - Carrier/Container classification: `Actor`, `Operation`, `Job`,
//!   `Capability`, `Routing`, `Coverage`, `Conformance`, `Schema` and `Codec`
//!   are shared operational primitives (mechanisms) around Containers, not
//!   Container fields; they own runtime state and typed rows.
//! - Canonical Container rows (`Carrier::Container<Kind>` with `Container` and
//!   `Notice` aliases and `Into_Container`): `Schema::Descriptor`
//!   (`DescriptorKind`), `Conformance::Certificate` (`CertificateKind`),
//!   `Job::{Record, Snapshot, Event}` (`JobRecordKind`, `JobSnapshotKind`,
//!   `JobEventKind`), `Operation::{Completion, MetricsSnapshot}`
//!   (`OperationCompletionKind`, `OperationMetricsSnapshotKind`),
//!   `Coverage::{GapEntry, CoverageReport, CoveragePlan}` (`GapEntryKind`,
//!   `CoverageReportKind`, `CoveragePlanKind`), `Capability::{Requirement,
//!   Resolution, Plan}` (`RequirementKind`, `ResolutionKind`, `PlanKind`),
//!   `Conformance::{Check, Suite, Report}` (`CheckKind`, `SuiteKind`,
//!   `ReportKind`) and `Routing::{PlanReport, Observation, ObservationReport}`
//!   (`PlanReportKind`, `ObservationKind`, `ObservationReportKind`).
//! - Operational mechanism primitives (runtime state, handles, budgets and
//!   transport, not Container rows): `Port`, `BytePort`, `BytePortReceiver`,
//!   `ByteSendError`, `ByteTrySendError`, `Ring`, `ByteRing`, `Latest`,
//!   `RequestSlab`, `Scratch`, `Supervisor`, `ChildID`, `ChildExit`,
//!   `ChildOutcome`, `RestartPolicy`, `Actor::{Outbox, ReactorHandle}`,
//!   `Job::{Handle, Options, CancelToken, Counters}`, `Operation::{Operations,
//!   OperationHandle, Metrics, Outcome}`, `Routing::{Router, Ledger, Health,
//!   EndpointStats, Candidate, Plan, Policy}`, `Coverage::{GapRing, Policy,
//!   Rule, Flags, RouteCounts, Classification}`, `Capability::{Capability,
//!   CapabilitySet, Coverage}`, `Schema::{Schema, Signature, Param,
//!   SchemaSummary}` and `Codec::CodecError`.
//! - Operational descriptors and values that are not Container rows:
//!   `Routing::{Endpoint, Contract, Decision}` are the routing mechanism's
//!   endpoint descriptor and policy values (no parallel Surface root;
//!   `Endpoint` remains an operational endpoint descriptor); `Job::Command` is
//!   the private typed actor command mailbox enum; closed vocabularies and
//!   errors (`Job::{RecordKind, RecordCause, RejectReason, JobError}`,
//!   `Operation::{CompletionStatus, OperationError, SubmitError}`,
//!   `Conformance::{Verdict, OracleKind}`, `Coverage::{Confidence, Decision,
//!   RuleKind}`, `Capability::{Fallback, Route}`, `Routing::{Fidelity, Kind,
//!   ResultKind}`, `Schema::{Mechanism, Plane, ReturnKind}`, `Codec::Shape`)
//!   are typed mechanism vocabularies, not rows.
//!
//! ## Limits
//!
//! - All state is in-process and non-durable; capacities are fixed at
//!   construction.
//! - `Port::close` marks the port closed for future sends; it does not close
//!   the receiving half, which drains queued values and ends when every port
//!   clone is dropped.
//! - `BytePort`'s byte budget is semaphore-backed and capped at `min(u32::MAX,
//!   Semaphore::MAX_PERMITS)`; a sender reserves its bytes before waiting for
//!   an item slot. Dropping the receiver closes the budget so byte waiters wake
//!   with `Closed`.
//! - `Supervisor` restarts only on panics (not on returned values or
//!   cancellation), drops panic payloads, and relies on unwinding so under
//!   `panic = "abort"` a panicking child aborts the process. `shutdown` returns
//!   `false` when children outlive its timeout; dropping the supervisor aborts
//!   whatever remains.
//! - `Scratch` allocations live until `reset` or drop; `allocated_bytes` is the
//!   arena's used bytes.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Actor;

pub use Actor::{Proactor, ProactorHandle, spawn_proactor};

pub mod Capability;

pub mod Coverage;

pub mod Job;

pub mod Operation;

pub use Operation::{
	AttemptPolicy,
	Completion,
	CompletionStatus,
	MetricsSnapshot,
	OperationError,
	OperationHandle,
	Operations,
	Outcome,
	SubmitError,
	spawn_operations,
};

pub mod Routing;

pub mod Schema;

pub mod Conformance;

pub mod Codec;

#[path = "BytePort.rs"]
mod BytePort_Impl;

pub use BytePort_Impl::{
	BytePort,
	BytePortReceiver,
	ByteSendError,
	ByteTrySendError,
	byte_bounded,
};

#[path = "Supervisor.rs"]
mod Supervisor_Impl;

pub use Supervisor_Impl::{
	ChildExit,
	ChildID,
	ChildOutcome,
	RestartPolicy,
	Supervisor,
};

#[path = "ByteRing.rs"]
mod ByteRing_Impl;

pub use ByteRing_Impl::ByteRing;

#[path = "Latest.rs"]
mod Latest_Impl;

pub use Latest_Impl::Latest;

#[path = "Port.rs"]
mod Port_Impl;

pub use Port_Impl::{Port, bounded};

#[path = "RequestSlab.rs"]
mod RequestSlab_Impl;

pub use RequestSlab_Impl::{RequestKey, RequestSlab};

#[path = "Ring.rs"]
mod Ring_Impl;

pub use Ring_Impl::Ring;

#[path = "Scratch.rs"]
mod Scratch_Impl;

pub use Scratch_Impl::Scratch;
