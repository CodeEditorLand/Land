//! # Hosted::Platform::Process: one owner for child process leases, tree termination, verified stale-owner sweep and exit release
//!
//! ## Contract
//!
//! - `Ownership::Policy::Enum`: `Owned` children are killed with their whole
//!   tree when the lease is dropped or the host exits; `Detached` children are
//!   explicitly allowed to outlive the host and are never signalled by this
//!   module.
//! - `Ownership::Lease::Struct::Attach(PID, Policy, Grace)` /
//!   `Attach_Limited(PID, Policy, Grace, Limits) -> Result<Lease, String>`: on
//!   Windows an `Owned` lease creates a Job Object, sets
//!   `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` plus the optional
//!   `Ownership::Limits` restrictions (`Memory_Bytes` per-process/job-wide
//!   committed memory, `CPU_Rate` hard rate cap, `Die_On_Unhandled_Exception`;
//!   the plain `Attach` passes empty limits), assigns `PID` to it and retains
//!   the job handle for the lifetime of the lease, so closing the handle (drop,
//!   release, process exit, crash or `TerminateProcess`) kills every process
//!   still in the job. On Unix an `Owned` lease terminates the process group
//!   (or the direct PID when no group with that id exists) with `SIGTERM`,
//!   `Grace`, then `SIGKILL`; pre-exec Unix policy lives on
//!   `Hosted::Process::Specification::Specification`. `Detached` records only the PID.
//! - `Ownership::Lease::Struct::Terminate(&self)`: immediate whole-tree
//!   termination for an owned lease (`TerminateJobObject` on Windows; group/PID
//!   `SIGKILL` after grace on Unix). Dropping an owned lease releases it: on
//!   Windows closing the job handle is the kill-on-close signal; on Unix it
//!   runs the same termination.
//! - `Ownership::Lease::Struct::Usage(&self) -> Usage`: aggregate CPU time and
//!   peak working set accounted to the lease's Windows job object (including
//!   terminated descendants) when the platform exposes job accounting; `None`
//!   fields elsewhere.
//! - `Ownership::Registry::{Hold::Fn, Release::Fn, Release_PID::Fn,
//!   Release_All::Fn, Has::Fn, PID::Fn}`: the process-wide named lease table.
//!   `Hold` replaces a same-named lease (returning the previous one so dropping
//!   it terminates the old owned process); `Release` removes and drops one
//!   lease; `Release_PID` removes and drops it only when the stored lease still
//!   names that PID, so a late reaper or hard kill cannot drop a newer lease
//!   for the same name; `Release_All` drains and drops every lease, which
//!   terminates all owned children and leaves detached ones running.
//! - `Native::Terminate_Tree::Fn(PID, Grace) -> usize`: cross-platform tree
//!   termination for a process this module does not hold a lease for. Windows
//!   snapshots the process tree with `CreateToolhelp32Snapshot`, then calls
//!   `TerminateProcess` on every descendant and finally the root; it never
//!   shells out to `taskkill`. Unix signals the descendants/group with
//!   `SIGTERM`, waits `Grace`, then `SIGKILL`s. PID `0` and the current process
//!   are refused.
//! - `Native::Observe::Fn(PID) -> Observed`: one process identity snapshot
//!   (`Image`, `Command_Line`, `Created_At` epoch milliseconds, any of which
//!   may be missing when the process cannot be queried). Windows uses
//!   `QueryFullProcessImageNameW`, `NtQueryInformationProcess` command-line
//!   information and `GetProcessTimes`; Linux reads `/proc/<pid>`; other Unix
//!   platforms (macOS/BSD) read `ps -p PID -o args=` through
//!   `Hosted::Process::Run::Block` as a documented fallback, reporting the first
//!   token as `Image`, the full line as `Command_Line` and no `Created_At`.
//! - `Native::Working_Directory::Fn(PID) -> Option<String>`: live current
//!   working directory: Linux `read_link("/proc/<PID>/cwd")`; macOS
//!   `proc_pidinfo(PROC_PIDVNODEPATHINFO)` flattened `pvi_cdir.vip_path`; PID
//!   `0`, Windows/other unsupported platforms or read failure return `None`.
//! - `Verify::Expected::Struct`: the verified-owner description: required
//!   `Image` basename, required `Command_Line_Fragments` (all must occur), and
//!   required `Created_Before` epoch-millisecond upper bound (the candidate
//!   must have been created strictly before it; callers pass
//!   `Native::Current_Created_At::Fn()` of the host so a concurrent or newer
//!   instance is never stale).
//! - `Verify::Classify::Fn(&Observed, &Expected, Self_PID, Ignore_Case) ->
//!   Verdict` (see `Verify::Classify::Fn`): pure ownership decision.
//!   `Self_Process` for the host PID; `Unverified` for a missing image, missing
//!   command line when fragments are required, missing creation time or empty
//!   expected image; `Foreign_Image` for another image basename;
//!   `Foreign_Command_Line` when a required fragment is absent;
//!   `Newer_Than_Bound` when the process was created at or after
//!   `Created_Before`; only a process passing every check is `Stale`.
//! - `Sweep::Listener_PIDs::Fn(Port) -> Vec<u32>`: listening TCP sockets on
//!   `Port` and their owning PIDs (Windows `GetExtendedTcpTable` IPv4 and IPv6;
//!   Linux `/proc/net/tcp{,6}` + `/proc/<pid>/fd` socket inodes; other Unix
//!   platforms return empty).
//! - `Sweep::Sweep_Listener::Fn(Port, &Expected, Grace) -> Sweep_Report`:
//!   discovers listeners, observes each, classifies, terminates only `Stale`
//!   owners via `Native::Terminate_Tree::Fn`, and reports every candidate with
//!   its verdict and whether termination left it dead. A listener that fails
//!   any verification check is reported and left running: there is no blind
//!   port kill.
//! - `Native::Current_Created_At::Fn() -> Option<u64>`: this process's creation
//!   time in epoch milliseconds (Windows `GetProcessTimes`; Linux
//!   `/proc/self/stat` with `/proc/stat` `btime`; macOS
//!   `proc_pidinfo(PROC_PIDTBSDINFO)`; other platforms `None`, which makes
//!   callers refuse an unverified sweep).
//! - `Native::Is_Alive::Fn(PID) -> bool`: best-effort liveness probe. Windows
//!   uses `OpenProcess` plus a zero-timeout wait and treats
//!   `ERROR_ACCESS_DENIED` as alive. Unix uses `kill(PID, 0)`: success and
//!   `EPERM` (the process exists but belongs to another user) are alive,
//!   `ESRCH` is dead, and any other probe error is conservatively
//!   alive/unknown. PID `0` is never alive.
//! - `Ownership::Install_Exit_Hook::Fn()`: idempotently chains the process
//!   panic hook so a panic calls `Ownership::Registry::Release_All::Fn()`
//!   before the previous hook runs, and on Unix registers an `atexit` handler
//!   for `std::process::exit`; Windows normal and forced exits are covered by
//!   the job handles themselves.
//! - Pure helpers `Verify::Image_Matches::Fn`,
//!   `Verify::Command_Line_Matches::Fn`, `Sweep::Port_From_Network_Order::Fn`,
//!   `Sweep::Select_Listener_PIDs::Fn`, `Native::Collect_Descendants::Fn`,
//!   `Native::File_Time_To_Unix_Millis::Fn` and Unix-only
//!   `Native::Unix::Is_Alive_From_Error::Fn` carry the classification/ownership
//!   logic with no OS calls so they can be compiled and tested in isolation.
//! - `Supervisor` is the one typed supervisor/state machine for named
//!   long-lived children (Cocoon, Air, the vanilla server, sidecars):
//!   `ChildSpecification` (shared `Hosted::Process::Specification::Specification` command,
//!   readiness probe, restart/backoff policy, shutdown order, ownership, lease
//!   grace, bounded log channel and correlated `Event_Sink`),
//!   `Runtime::Start::Fn`/`Runtime::Handle::Struct`/
//!   `Runtime::Control::Stop::Fn`/ `Runtime::Control::Stop_All::Fn`, named
//!   restart controls, ordered shutdown, correlated
//!   `Log_Record`/`Supervisor_Event` streams and the pure `Supervisor_State`
//!   machine. It reuses this module's `Ownership::Lease::Struct`,
//!   `Ownership::Registry`, `Native::Terminate_Tree::Fn` and
//!   `Native::Is_Alive::Fn` for orphan prevention and settlement.
//!
//! ## Limits
//!
//! - Windows job assignment happens immediately after spawn; a descendant
//!   created in the narrow interval before `AssignProcessToJobObject` could
//!   escape the job (owned callers assign before forwarding IO or awaiting
//!   work). `Native::Terminate_Tree::Fn` covers existing descendants through
//!   the parent snapshot even when the job assignment failed.
//! - Windows `Native::Terminate_Tree::Fn` cannot enumerate a process tree that
//!   no longer has a live parent link, and `CreateToolhelp32Snapshot` is a
//!   snapshot: processes spawned after it are not included. Owned children do
//!   not rely on the snapshot because the job object owns the whole tree.
//! - `Native::Observe::Fn` and `Sweep::Sweep_Listener::Fn` cannot verify
//!   protected processes or processes whose command line/creation time is
//!   unreadable; those are `Unverified` and never terminated. IPv6 listeners
//!   are discovered on Windows only; Linux `/proc` parsing is Linux-only; other
//!   Unix platforms report no listeners, `Observe` reports no `Created_At`
//!   (candidates stay `Unverified`) and depends on `ps` (missing `ps` yields
//!   `Observed::Missing`), so the sweep remains a safe no-op.
//! - `Native::Is_Alive::Fn` can report an unreaped zombie as alive on Unix, and
//!   any Unix probe failure other than `ESRCH` (including `EPERM`) is
//!   conservatively alive/unknown; `Native::Terminate_Tree::Fn` is bounded by
//!   `Grace` regardless.
//! - `Native::Working_Directory::Fn` answers on Linux and macOS only; Windows
//!   and other Unix platforms return `None` (documented owner gap: no PEB read
//!   or `lsof` ABI is introduced), so callers keep their own fallback.
//! - `Ownership::Registry` is in-process only; it does not coordinate across
//!   Mountain instances. Cross-instance safety comes from
//!   `Sweep::Sweep_Listener::Fn` requiring the image, command line and
//!   creation-time bound to match a pre-existing stale owner.
//! - No Element, product or author names live here; callers pass their own
//!   registry names, image names and command-line fragments.
//!
//! ## Hierarchy
//!
//! - `Ownership`: `Policy`, `Lease` (with `Attach`, `Grace`, `ImplDrop`,
//!   `Is_Detached`, `Is_Enforced`, `PID`, `Policy`, `Terminate`, `Usage`),
//!   `Registry` (with `Has`, `Held`, `Hold`, `Lock`, `PID`, `Release`,
//!   `Release_All`, `Release_PID`), `Install_Exit_Hook` and `Unix_At_Exit`.
//! - `Verify`: `Expected`, `Observed` (with `Missing`), `Verdict` (with
//!   `Is_Stale`, `Label`), `Classify`, `File_Name`, `Image_Matches`,
//!   `Contains_Fragment` and `Command_Line_Matches`.
//! - `Sweep`: `Sweep_Candidate`, `Sweep_Report`, `Sweep_Listener`,
//!   `Listener_PIDs`, `Port_From_Network_Order`, `Select_Listener_PIDs` and
//!   `TCP_State_Listen`.
//! - `Native`: `Observe`, `Is_Alive`, `Current_Created_At`, `Working_Directory`,
//!   `Terminate_Tree`, `Collect_Descendants`, `File_Time_To_Unix_Millis`,
//!   `Windows_Epoch_Difference`, plus the `Windows` (SDK `Constants`, `Types`,
//!   `Kernel32`/`Ntdll`/`Iphlpapi` foreign declarations and `Attach`,
//!   `Close_Handle`, `Command_Line`, `Creation_Time`, `Current_Created_At`,
//!   `Image_Path`, `Is_Alive`, `Last_Error`, `Listener_PIDs`, `Observe`,
//!   `Process_Rows`, `TCP_Rows`, `Terminate_Job`, `Terminate_PID`,
//!   `Terminate_Tree`) and `Unix` (`Descendants_Of`, `Is_Alive`,
//!   `Is_Alive_From_Error`, `Listener_PIDs`, `Observe`, `Probe_Alive`,
//!   `Process_Created_At`, `Terminate_Tree`) backends.
//! - `Supervisor` and `Usage` keep their own contracts; `Test` holds one leaf
//!   per unit test plus its fixtures.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Native;

pub mod Ownership;

pub mod Supervisor;

pub mod Sweep;

pub mod Usage;

pub mod Verify;

#[cfg(test)]
mod Test;
