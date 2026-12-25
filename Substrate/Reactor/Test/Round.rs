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
//! - `Actor::Reactor` and `Actor::Proactor` MUST process items in FIFO order,
//!   in batches of at most 64, and emit outbox events in order.
//! - `RequestSlab<T>` MUST reject stale keys and never alias a reused slot.
//! - `Scratch` MUST allocate strings and copied slices and reclaim them on
//!   `reset`.
//! - `Capability::Plan` MUST resolve a requirement to `Route::Native` only when
//!   its capability is available, otherwise to its declared fallback route, and
//!   report missing capability ids through `Coverage`.
//!
//! ## Limits
//!
//! - In-process only; batching assertions rely on the current-thread Tokio test
//!   runtime not polling the spawned runner until the test yields.
//! - No durability, cross-process transport or timing is covered.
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

#[path = "Round/Api_Surface.rs"]
mod Api_Surface;

#[path = "Round/ByteRing_Keeps_Newest_Suffix.rs"]
mod ByteRing_Keeps_Newest_Suffix;

#[path = "Round/Capability_Plan_Resolves_And_Reports.rs"]
mod Capability_Plan_Resolves_And_Reports;

#[path = "Round/Latest_Coalesces.rs"]
mod Latest_Coalesces;

#[path = "Round/Port_Bounds_And_Closure.rs"]
mod Port_Bounds_And_Closure;

#[path = "Round/Proactor_Orders_And_Batches.rs"]
mod Proactor_Orders_And_Batches;

#[path = "Round/RequestSlab_Rejects_Stale_Keys.rs"]
mod RequestSlab_Rejects_Stale_Keys;

#[path = "Round/Ring_Bounds_And_Order.rs"]
mod Ring_Bounds_And_Order;

#[path = "Round/Scratch_Resets_And_Allocates.rs"]
mod Scratch_Resets_And_Allocates;
