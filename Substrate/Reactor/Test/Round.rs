//! # Reactor::Test::Round: bounded rings, ports, latest values, actors and arenas
//!
//! ## Contract
//!
//! - `Ring<T>` MUST behave as a bounded FIFO that evicts oldest on `push`,
//!   evicts newest on `push_front`, retains nothing at capacity zero and keeps
//!   its `dropped` count across `clear`.
//! - `ByteRing` MUST retain the newest `capacity` bytes and count every byte
//!   dropped from the front.
//! - `Port<T>` MUST enforce its bounded buffer and `Latest<T>` MUST coalesce
//!   intermediate values.
//! - `BytePort<T>` MUST enforce both its item bound and its shared byte budget,
//!   release bytes on receive and return reservations when a send is cancelled,
//!   closed or refused.
//! - `Supervisor<T>` MUST own child tasks in a `JoinSet`, report terminal
//!   exits, abort and shut down within a timeout, and restart panicking
//!   restartable children only up to the policy bound.
//! - `Ring` and `ByteRing` convenience helpers MUST preserve oldest-first
//!   order, and randomized sequences MUST match a `VecDeque` reference model.
//! - Panicking operation attempts MUST settle as `Cancelled` without leaking
//!   slots or permits, cancellation MUST beat a zero timeout, huge backoffs
//!   MUST be interruptible, and racing `cancel`/`complete` MUST settle each key
//!   exactly once.
//! - BigInt literals (`123n`) and overflowed numeric literals (`1e999`) MUST
//!   follow the documented Codec limits.
//! - `Actor::Reactor` and `Actor::Proactor` MUST process items in FIFO order,
//!   in batches of at most 64, and emit outbox events in order.
//! - `RequestSlab<T>` MUST reject stale keys and never alias a reused slot.
//! - `Scratch` MUST allocate strings and copied slices and reclaim them on
//!   `reset`.
//! - `Capability::Plan` MUST resolve a requirement to `Route::Native` only when
//!   its capability is available, otherwise to its declared fallback route, and
//!   report missing capability ids through `Coverage`.
//! - `Job::start` MUST own one keyed single-flight broker: coalesce duplicate
//!   keys into one flight with shared replies, refuse distinct keys at the
//!   permit bound without running them, bound every flight by one total
//!   deadline, signal a cooperative `CancelToken`, reject stale operation keys
//!   and older generations, record outcomes in a bounded ledger with
//!   cumulative counters and a `Latest<Snapshot>`, and shut down gracefully
//!   when the last handle is dropped.
//! - `Operation::Operations` MUST admit futures and retryable factories under a
//!   bounded in-flight permit pool, register each under a generational
//!   `RequestKey` in a `RequestSlab`, settle each exactly once (completed,
//!   failed, degraded, timed-out, cancelled or externally completed), reply to
//!   the caller's `OperationHandle`, route one typed `Completion` to a
//!   `Actor::Proactor`, reject stale keys after slot reuse, clean up on handle
//!   drop, and count every lifecycle event in `MetricsSnapshot`.
//!
//! ## Limits
//!
//! - In-process only; batching assertions rely on the current-thread Tokio test
//!   runtime not polling the spawned runner until the test yields.
//! - No durability, cross-process transport or timing is covered.
//! - Operation suites share one multi-thread Tokio runtime and use short real
//!   timeouts; they assert observable events and cleanup rather than fixed
//!   scheduling delays.
//!
//! Because: the substrate is the shared bounded-window and actor runner layer,
//! so ordering, capacity and stale-key safety are the contract.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

#[path = "Round/Actor_Orders_Replies_And_Batches.rs"]
mod Actor_Orders_Replies_And_Batches;

#[path = "Round/API_Surface.rs"]
mod API_Surface;

#[path = "Round/BestEffort_Degrades_Predictably.rs"]
mod BestEffort_Degrades_Predictably;

#[path = "Round/ByteRing_Keeps_Newest_Suffix.rs"]
mod ByteRing_Keeps_Newest_Suffix;

#[path = "Round/BytePort_Budgets_And_Backpressure.rs"]
mod BytePort_Budgets_And_Backpressure;

#[path = "Round/Capability_Plan_Resolves_And_Reports.rs"]
mod Capability_Plan_Resolves_And_Reports;

#[path = "Round/Codec_Number_Literal_Limits.rs"]
mod Codec_Number_Literal_Limits;

#[path = "Round/Coverage_Classifies_And_Bounds.rs"]
mod Coverage_Classifies_And_Bounds;

#[path = "Round/Codec_Derives_Shapes_And_Validates.rs"]
mod Codec_Derives_Shapes_And_Validates;

#[path = "Round/Conformance_Suites_Certify.rs"]
mod Conformance_Suites_Certify;

#[path = "Round/Job_Broker_Bounds_And_Rejects.rs"]
mod Job_Broker_Bounds_And_Rejects;

#[path = "Round/Job_Broker_Cancels_And_Times_Out.rs"]
mod Job_Broker_Cancels_And_Times_Out;

#[path = "Round/Job_Broker_Coalesces_And_Replies.rs"]
mod Job_Broker_Coalesces_And_Replies;

#[path = "Round/Job_Broker_Invalidates_And_Rejects_Stale.rs"]
mod Job_Broker_Invalidates_And_Rejects_Stale;

#[path = "Round/Job_Broker_Shuts_Down_And_Publishes.rs"]
mod Job_Broker_Shuts_Down_And_Publishes;

#[path = "Round/Job_Support.rs"]
mod Job_Support;

#[path = "Round/Latest_Coalesces.rs"]
mod Latest_Coalesces;

#[path = "Round/Operation_Bounds_And_Rejects_Stale.rs"]
mod Operation_Bounds_And_Rejects_Stale;

#[path = "Round/Operation_Cancels_And_Times_Out.rs"]
mod Operation_Cancels_And_Times_Out;

#[path = "Round/Operation_Delivers_Completions_By_Key.rs"]
mod Operation_Delivers_Completions_By_Key;

#[path = "Round/Operation_Metrics_And_Retries.rs"]
mod Operation_Metrics_And_Retries;

#[path = "Round/Operation_Support.rs"]
mod Operation_Support;

#[path = "Round/Operation_Stress_And_Edge_Cases.rs"]
mod Operation_Stress_And_Edge_Cases;

#[path = "Round/Port_Bounds_And_Closure.rs"]
mod Port_Bounds_And_Closure;

#[path = "Round/Proactor_Orders_And_Batches.rs"]
mod Proactor_Orders_And_Batches;

#[path = "Round/RequestSlab_Rejects_Stale_Keys.rs"]
mod RequestSlab_Rejects_Stale_Keys;

#[path = "Round/Ring_Bounds_And_Order.rs"]
mod Ring_Bounds_And_Order;

#[path = "Round/Ring_Helpers_And_Properties.rs"]
mod Ring_Helpers_And_Properties;

#[path = "Round/Routing_Resolves_Semantics_And_Records.rs"]
mod Routing_Resolves_Semantics_And_Records;

#[path = "Round/Scratch_Resets_And_Allocates.rs"]
mod Scratch_Resets_And_Allocates;

#[path = "Round/Schema_Canonical_Plane.rs"]
mod Schema_Canonical_Plane;

#[path = "Round/Supervisor_Supervises_Children.rs"]
mod Supervisor_Supervises_Children;
