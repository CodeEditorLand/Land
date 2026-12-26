//! # Reactor::Actor: typed command/event actors and completion proactors
//!
//! ## Contract
//!
//! - `Reactor` MUST handle each command synchronously through `handle(command,
//!   out)`, emitting zero or more events into its `Outbox`.
//! - `spawn` MUST run the reactor on the current Tokio runtime over a bounded
//!   command port, drain commands in FIFO order in batches of at most 64 (the
//!   first via `recv`, up to 63 more via `recv_many`), and pass each batch's
//!   outbox events to `sink` in order.
//! - `Proactor` is the completion-driven counterpart to `Reactor`: each
//!   completion is handled through `completed(completion, out)` by the same
//!   bounded, batched runner.
//! - `Outbox` MUST collect events for one batch and yield them in push order.
//! - `ReactorHandle` and `ProactorHandle` MUST send typed commands or
//!   completions over the bounded port, with `send` waiting for capacity and
//!   `try_send` refusing when full; `close` refuses further sends from every
//!   clone while queued items drain.
//! - `spawn_in` and `spawn_proactor_in` MUST run the same batching runner as
//!   `spawn` and `spawn_proactor`, but spawn the task into a caller-provided
//!   `tokio::task::JoinSet<()>` so a `Supervisor` can own actor lifetimes.
//!
//! ## Limits
//!
//! - One reactor owns its state; commands are handled sequentially on one Tokio
//!   task.
//! - The runner calls only `handle` (or `completed`); `on_event` is available
//!   for manual composition and is never called by the runner.
//! - `spawn` and `spawn_proactor` require a Tokio runtime context and clamp a
//!   zero capacity to one.

#[path = "Actor/Outbox.rs"]
mod Outbox_Impl;

pub use Outbox_Impl::Outbox;

#[path = "Actor/Proactor.rs"]
mod Proactor_Impl;

pub use Proactor_Impl::Proactor;

#[path = "Actor/ProactorHandle.rs"]
mod ProactorHandle_Impl;

pub use ProactorHandle_Impl::ProactorHandle;

#[path = "Actor/Reactor.rs"]
mod Reactor_Impl;

pub use Reactor_Impl::Reactor;

#[path = "Actor/ReactorHandle.rs"]
mod ReactorHandle_Impl;

pub use ReactorHandle_Impl::ReactorHandle;

#[path = "Actor/Runner.rs"]
mod Runner;

#[path = "Actor/Spawn.rs"]
mod Spawn_Impl;

pub use Spawn_Impl::spawn;

#[path = "Actor/Spawn_Proactor.rs"]
mod Spawn_Proactor_Impl;

pub use Spawn_Proactor_Impl::spawn_proactor;

#[path = "Actor/Spawn_In.rs"]
mod Spawn_In_Impl;

pub use Spawn_In_Impl::spawn_in;

#[path = "Actor/Spawn_Proactor_In.rs"]
mod Spawn_Proactor_In_Impl;

pub use Spawn_Proactor_In_Impl::spawn_proactor_in;
