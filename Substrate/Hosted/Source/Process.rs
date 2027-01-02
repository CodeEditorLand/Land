//! # Hosted::Process: one child command with bounded output, cancellation, deadline and tree kill
//!
//! ## Contract
//!
//! - `Specification::Struct`: the program, arguments, working directory,
//!   environment, stdin/stdout/stderr modes, optional total `Timeout`, bounded
//!   per-stream `OutputLimit`, `KillGrace`, `HideConsole`, the sandbox policy
//!   fields `Process_Group`, `Memory_Limit_Bytes`, `Parent_Death_Signal` and
//!   `Sandbox_Profile`, and `Ownership_Limits` (optional owned-lease Windows
//!   job restrictions: committed-memory caps, hard CPU rate,
//!   die-on-unhandled-exception). `New(Program)` starts from safe defaults: null
//!   stdin, captured stdout/stderr, no deadline, a 1 MiB capture limit, a 250
//!   ms kill grace, a hidden console on Windows, its own Unix process group, no
//!   memory limit, parent-death signal or macOS sandbox profile, and empty
//!   ownership limits.
//! - `Cancellation`: the one `Hosted::Time::Scope` cancellation/disposal tree
//!   (re-exported, not a second token). `Cancel()` is idempotent and reports
//!   whether this call requested cancellation; `Is_Cancelled()` reads the flag;
//!   `Wait()` resolves once cancellation has been requested (immediately when
//!   it already has) with the typed `Hosted::Time::Cancel_Reason`.
//! - `Run::Await(&Specification, &Cancellation) -> Result<Outcome, Error>`:
//!   spawns the child in its own process group (Unix) with a hidden console
//!   (Windows), reads stdout/stderr concurrently, and settles exactly once:
//!   `Status::Exited` with the real exit code, `Status::TimedOut` when the
//!   total deadline passes, or `Status::Cancelled` when the token is cancelled.
//!   Timeout and cancellation terminate the whole process tree (Unix: `SIGTERM`
//!   to the group, `KillGrace`, then `SIGKILL`; Windows:
//!   `Platform::Process::Native::Terminate_Tree::Fn`), reap the direct child
//!   and stop reading.
//! - `Run::Block(&Specification, &Cancellation) -> Result<Outcome, Error>`: the
//!   blocking form for synchronous callers; it runs the same runner on a
//!   private thread with a current-thread Tokio runtime, so it is safe to call
//!   from a blocking pool or from inside another runtime.
//! - `Run::Await_Observed(&Specification, &Cancellation, &Observer)`: the same
//!   run with a synchronous `Observer(PID)` invoked immediately after a
//!   successful spawn and before any guard, lease or IO forwarding, used by
//!   `Hosted::Platform::Process::Supervisor` to attach the named lease and
//!   publish the PID.
//! - `Outcome::Struct`: `Status`, `ExitCode` (`None` when the child died by
//!   signal), `Success` (only `Status::Exited` with code `0`), bounded
//!   `Stdout`/`Stderr` `Capture`s, `InputError` (a failed `Stdin::Bytes`
//!   write), `Elapsed` and `Usage` (aggregate child CPU and peak working set
//!   when the shared `Platform::Process::Usage` owner exposes them).
//! - `Capture::ValidateCapture`: `Bytes` (at most `OutputLimit`), `Total` bytes
//!   read from the stream and `Truncated` when more bytes arrived than were
//!   kept. `Text()` decodes lossily.
//! - `Output::Enum`: `Capture` (bounded into the outcome), `Inherit` (the child
//!   writes to the parent's stream; outcome capture stays empty), `Discard`
//!   (drained and counted, not kept) or `Stream(Sender)` (each read chunk is
//!   forwarded to a caller-owned bounded Tokio channel; the outcome keeps no
//!   bytes for that stream but still counts `Total`). `Null` attaches the
//!   stream to the null device.
//! - `Spawn::Live(&Specification, Policy, Option<&Cancellation>) ->
//!   Result<Child, Error>`: synchronously spawns one live child through the
//!   same fallible command builder as `Run` (applying `Process_Group`,
//!   `Memory_Limit_Bytes`, `Parent_Death_Signal` and the macOS
//!   `Sandbox_Profile` wrapper), attaches an owned or detached
//!   `Platform::Process::Ownership::Lease::Struct` in the named
//!   `Ownership::Registry` (owned leases are killed with the tree on drop,
//!   cancellation, timeout or host exit; detached leases are never signalled),
//!   arms an optional timeout/cancellation watcher on a `Hosted::Execution`
//!   background lane, and returns the `Child` handle. The owned lease carries
//!   `Specification::Ownership_Limits` into the Windows job; when a non-empty
//!   value cannot be attached the child is killed and reaped and
//!   `Error::Spawn` is returned (never an unconfined child), while an empty
//!   value keeps the drop-guard fallback.
//! - `Spawn::Detached(&Specification) -> Result<(), Error>`: spawn-and-forget
//!   form with synchronous spawn-error reporting; the child outlives the
//!   caller.
//! - `Child`: live child handle exposing `PID`, `Ownership` (and on Windows
//!   `Raw_Handle` for post-spawn Job Object attachment),
//!   `Take_Stdin`/`Take_Stdout`/`Take_Stderr` and their `_Async` Tokio pipe
//!   forms, `Try_Wait`, `Wait` (async, draining untaken piped output with the
//!   same bounded `Capture`/`Discard`/`Stream` rules as `Run`), `Wait_Blocking`
//!   and `Terminate` (synchronous tree kill). Dropping an owned child
//!   terminates its whole tree and reaps the direct child; dropping a detached
//!   child leaves it running.
//! - Dropping the `Await` future (for example on task abort) synchronously
//!   terminates the process tree and aborts the reader tasks; dropping the
//!   `Block` caller is not observed until the worker finishes.
//! - `Terminate::Tree(PID, Grace)`: the same tree termination for a PID a
//!   caller owns outside this runner (for example a previously handed-off child
//!   PID).
//! - `MUST` never panic on a child that ignores `SIGTERM`, closes its pipes
//!   early, exits before the deadline or never writes output: the grace elapses
//!   into `SIGKILL` / `taskkill /F`, readers treat EOF and read errors as the
//!   end of the stream, and a bounded drain waits only `Drain_Grace` before
//!   aborting readers.
//!
//! ## Limits
//!
//! - Non-zero exits are structured `Ok(Outcome)` values, not `Error`s; only
//!   spawn failure, wait failure and blocking-runtime setup failure are
//!   `Error`s.
//! - Stdin is null, inherited, a one-shot `Stdin::Bytes` payload written from
//!   an owned writer task and then closed, or `Stdin::Piped` (piped and held
//!   open without writing until the run ends) for `Run::Await`. Interactive
//!   duplex conversations use `Spawn::Live` and the `Child` pipe handles.
//! - Unix sandbox policy is applied in the child before `exec`: `Process_Group`
//!   calls `process_group(0)`, `Memory_Limit_Bytes` sets `RLIMIT_AS`, and
//!   `Parent_Death_Signal` sets `PR_SET_PDEATHSIG(SIGKILL)` on Linux/Android;
//!   `Sandbox_Profile` wraps the program in `/usr/bin/sandbox-exec -p <profile>
//!   <program>` on macOS and is a configuration error elsewhere.
//! - On Windows `Run::Await` attaches the child to a kill-on-close job lease
//!   from `Hosted::Platform::Process`; closing the lease at the end of the run
//!   terminates descendants that outlived a natural exit, and cancellation,
//!   timeout and drop close it immediately. If job attachment fails, the
//!   `Hosted::Platform::Process::Native::Terminate_Tree::Fn` snapshot walk
//!   remains the fallback. Unix also `SIGKILL`s the remaining process group
//!   after a natural exit.
//! - Streaming uses backpressure: a full bounded channel pauses the reader
//!   until the receiver drains it, while timeout, cancellation and drop still
//!   terminate the child. `Inherit`, `Null`, `Discard` and `Stream` do not
//!   populate the outcome capture for that stream.
//! - Native targets only (the module is absent on `wasm` targets); console
//!   hiding is a Windows `CREATE_NO_WINDOW` flag and is a no-op elsewhere.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub use crate::Time::Cancellation;

#[path = "Process/Capture.rs"]
mod Capture_Impl;

pub use Capture_Impl::Capture;

#[path = "Process/Child.rs"]
mod Child_Impl;

pub use Child_Impl::Child;

#[path = "Process/Error.rs"]
mod Error_Impl;

pub use Error_Impl::Error;

#[path = "Process/Outcome.rs"]
mod Outcome_Impl;

pub use Outcome_Impl::Outcome;

#[path = "Process/Output.rs"]
mod Output_Impl;

pub use Output_Impl::Output;

pub mod Run;

pub mod Spawn;

#[path = "Process/Specification.rs"]
mod Specification_Impl;

pub use Specification_Impl::Specification;

#[path = "Process/Status.rs"]
mod Status_Impl;

pub use Status_Impl::Status;

#[path = "Process/Stdin.rs"]
mod Stdin_Impl;

pub use Stdin_Impl::Stdin;

pub mod Terminate;
