//! # Hosted::Platform::Process::Supervisor: one typed supervisor and state machine for named long-lived children
//!
//! ## Contract
//!
//! - `ChildSpecification`: declarative child specification - stable `Name`,
//!   shared `Hosted::Process::Specification::Specification` command, `Readiness_Probe`,
//!   `Restart_Policy`, `Shutdown_Order`, `Ownership`, `Lease_Grace`,
//!   `Log_Capacity`, correlated `Event_Sink` and an optional product
//!   `Respawn` closure that rebuilds the next generation.
//! - `Runtime::Start::Fn(Specification) -> Result<Runtime::Handle::Struct,
//!   Runtime::Start_Error::Enum>`: one named supervisor per `Name`; spawns
//!   through the shared `Hosted::Process::Run` runner, attaches the owned lease
//!   to the named `Registry` immediately after spawn, streams stdout/stderr
//!   into correlated `Log_Record`s, runs the declarative readiness probe and
//!   applies the restart policy on exit. Starting an already `Starting`/`Ready`
//!   name adopts the existing handle; `Stopping` is refused.
//! - `Runtime::Handle::{Name, PID, Snapshot, Wait_Ready, Request_Stop, Stop,
//!   Wait_Stopped}`: cloneable handle for the named supervisor. `Request_Stop`
//!   is synchronous (cancel run, release PID-scoped named lease, tree
//!   fallback); `Stop`/`Wait_Stopped` await settlement.
//! - `Runtime::Control::Stop_All::Fn() -> usize`: ordered shutdown across every
//!   named supervisor (ascending `(Shutdown_Order, Name)`, 5 s settle bound
//!   each).
//! - `Runtime::Query::{Snapshot, Is_Running, Handle}::Fn(Name)` and
//!   `Runtime::Control::{Stop, Stop_And_Wait, Wait_Stopped}::Fn(Name)`: table
//!   lookups/controls.
//! - Named restart controls persist across generations of the same name:
//!   `Runtime::Control::Restart::{Allow_Restart, Suppress_Restart,
//!   Prepare_Reload_Restart, Cancel_Reload_Restart, Begin_Restart, End_Restart,
//!   Schedule_Reload_Restart}::Fn`. `Restart_Scheduled` events carry the
//!   backoff delay and the delay is delivered to the per-name respawn worker
//!   installed by `ChildSpecification::With_Respawn`: it sleeps, asks
//!   `Begin_Restart`, runs the product `Respawn` closure, calls
//!   `End_Restart` and emits `Respawn_Started`/`Respawn_Settled`/
//!   `Respawn_Skipped`. The supervisor owns the budget, suppression, one-shot
//!   force flag and in-progress guard so no second worker overlaps.
//! - `Readiness_Probe::{Immediate, TCP, HTTP}` and `Probe_HTTP(URL,
//!   Request_Timeout)`; `Parse_HTTP_URL` and `Parse_Status_Code` are pure.
//! - `Supervisor_State`, `Phase`, `Readiness_State`, `Exit_Facts` and
//!   `Supervisor_Snapshot`: the pure lifecycle/restart/readiness state machine
//!   with no OS calls, exercised by unit tests in `cargo test -p Hosted --lib`.
//! - `Supervisor_Event` and `Log_Record`: typed correlated lifecycle and log
//!   stream (Name, `<Name>#g<Generation>`, PID, generation, stream, sequence).
//!
//! ## Limits
//!
//! - One child per name at a time; the table is in-process and never evicts.
//! - The supervisor does not prepare fresh environments on restart: the
//!   product supplies `Respawn` with `With_Respawn`; a specification without
//!   it still emits `Restart_Scheduled` but no worker respawns.
//! - Logs are line-oriented with a 1 MiB unterminated-line bound; two streams
//!   share one per-attempt sequence but not a pipe write order.
//! - `Ownership::Policy::Enum::Detached` records the PID only and is never
//!   signalled; owned children get a kill-on-close Windows job lease (or Unix
//!   process group) attached immediately after spawn, with
//!   `Native::Terminate_Tree::Fn` as the fallback.
//! - Native targets only; no product or Element names live here.
//!
//! Schema index: this file declares its child leaves directly (no legacy
//! `#[path]` or `pub use` facades); each child module owns its items at its
//! path-qualified leaf location and `Runtime` is the nameless leaf tree.

pub mod Child_Specification;

pub mod Log_Record;

pub mod Readiness_Probe;

pub mod Respawn;

pub mod Restart_Policy;

pub mod Supervisor_Event;

pub mod Supervisor_State;

pub mod Runtime;
