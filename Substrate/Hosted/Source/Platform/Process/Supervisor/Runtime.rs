//! # Hosted::Platform::Process::Supervisor::Runtime: named supervisor table, actor and handle
//!
//! ## Contract
//!
//! - `Start::Fn(Specification) -> Result<Handle::Struct, Start_Error::Enum>`:
//!   creates or reuses the named supervisor, atomically begins a generation,
//!   spawns one actor task built on `Hosted::Process::Run::Await_Observed`, and
//!   resolves once the spawn observer reported the direct child PID. Starting a
//!   name that is already `Starting` or `Ready` adopts and returns the existing
//!   handle (single owner: never two children for one name); `Stopping` is
//!   refused with `Start_Error::Enum::Stopping`; a spawn failure is
//!   `Start_Error::Enum::Spawn`.
//! - The observer runs immediately after spawn, before any IO forwarding: it
//!   attaches the lease (`Ownership::Policy::Enum::Owned` into the named
//!   `Ownership::Registry`, or a PID-only `Ownership::Policy::Enum::Detached`
//!   record), stores the PID, emits `Spawned` (or `Lease_Failed`), answers the
//!   caller's oneshot and starts the readiness probe task (or settles `Ready`
//!   immediately for `Readiness_Probe:: Immediate`).
//! - The actor runs the child through `Run::Await_Observed` with
//!   `Output::Stream` pipes, two bounded log pumps (one per stream), a
//!   per-attempt `AtomicU64` sequence and a `<Name>#g<Generation>` correlation.
//!   It releases the named lease PID-scoped when the run settles, emits
//!   `Exited` before the snapshot leaves the running phase, then applies
//!   `Decide_Restart` and emits `Restart_Scheduled` or `Restart_Refused`.
//!   `Request_Stop` (sync) cancels the active run, releases the named lease and
//!   calls `Native::Terminate_Tree::Fn` as the fallback; the actor then emits
//!   `Stopped`. `Stop`/`Wait_Stopped` await settlement.
//! - `Control::Stop_All::Fn() -> usize` stops every named supervisor in
//!   ascending `(Shutdown_Order, Name)` order, sequentially, each bounded by a
//!   5 s settle timeout, and returns how many were active or backing off.
//! - Named control functions (`Control::Restart::{Allow_Restart,
//!   Suppress_Restart, Prepare_Reload_Restart, Cancel_Reload_Restart,
//!   Begin_Restart, End_Restart, Schedule_Reload_Restart}::Fn`) operate on the
//!   persistent per-name state, so a restart budget, suppression and force
//!   flags survive exits and relaunches exactly as the Mountain Cocoon
//!   lifecycle expects. `Schedule_Reload_Restart` emits `Restart_Scheduled`
//!   and delivers the delay to the installed respawn worker; an absent worker
//!   leaves only the event.
//! - `Query::Snapshot::Fn(Name) -> Option<Supervisor_Snapshot>`,
//!   `Query::Is_Running::Fn(Name)`, `Query::Handle::Fn(Name)` and
//!   `Control::Stop::Fn(Name)` are read/control helpers over the table.
//!
//! ## Limits
//!
//! - The table is in-process and never evicts entries; one `Arc` per distinct
//!   name lives for the host lifetime (a handful of product children).
//! - `Event_Sink` is called synchronously without holding the state lock; a
//!   sink that blocks stalls log pumps and backpressures the child's pipes.
//! - `Runtime::Control::Stop_All::Fn` awaits each child's settlement up to 5 s;
//!   a process that ignores tree termination keeps its `Stopping` phase until
//!   the runner returns and the caller continues to the next name.
//!
//! ## Categories
//!
//! - `Start` and `Start_Error` own the spawn entry and its error enum; `Handle`
//!   owns the cloneable handle and its method leaves.
//! - `Query` groups the table read helpers (`Handle`, `Is_Running`, `Snapshot`)
//!   and `Control` groups the stop/wait controls plus `Control::Restart`.
//! - `Attempt` owns the actor generation (`Run_Attempt`, `Pump_Logs`,
//!   `Emit_Log`, `Probe_Readiness`, `Request_Stop_Inner`, `Wait_Ready_Inner`,
//!   `Wait_Stopped_Inner`); `Respawn` owns the per-name rebuild worker and
//!   delay delivery; `State` owns `Supervisor_Inner`, `Attempt_Control`,
//!   `Spawn_Slot`, `Table`, `Lock`, `Entry`, `Lookup` and `Lookup_All`; `Limit`
//!   owns the log-line and settle bounds.
//!
//! Schema index: this file declares its children only; `Test` holds the unit
//! tests.

pub(super) mod Attempt;

pub mod Control;

pub mod Handle;

pub(super) mod Limit;

pub mod Query;

pub(super) mod Respawn;

pub mod Start;

pub mod Start_Error;

pub(super) mod State;

#[cfg(test)]
mod Test;
