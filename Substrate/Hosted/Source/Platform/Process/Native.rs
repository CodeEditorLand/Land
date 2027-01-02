//! # Hosted::Platform::Process::Native: OS-facing process observation, liveness, tree termination and helpers
//!
//! ## Contract
//!
//! - `Observe::Fn(PID) -> Observed`: one process identity snapshot (`Image`,
//!   `Command_Line`, `Created_At` epoch milliseconds, any of which may be
//!   missing when the process cannot be queried). Windows uses
//!   `QueryFullProcessImageNameW`, `NtQueryInformationProcess` command-line
//!   information and `GetProcessTimes`; Linux reads `/proc/<pid>`; other Unix
//!   platforms (macOS/BSD) read `ps -p PID -o args=` through
//!   `Hosted::Process::Run::Block` as a documented fallback, reporting the first
//!   token as `Image`, the full line as `Command_Line` and no `Created_At`.
//! - `Terminate_Tree::Fn(PID, Grace) -> usize`: cross-platform tree termination
//!   for a process this module does not hold a lease for. Windows snapshots the
//!   process tree with `CreateToolhelp32Snapshot`, then calls
//!   `TerminateProcess` on every descendant and finally the root; it never
//!   shells out to `taskkill`. Unix signals the descendants/group with
//!   `SIGTERM`, waits `Grace`, then `SIGKILL`s. PID `0` and the current process
//!   are refused.
//! - `Is_Alive::Fn(PID) -> bool`: best-effort liveness probe. Windows uses
//!   `OpenProcess` plus a zero-timeout wait and treats `ERROR_ACCESS_DENIED` as
//!   alive. Unix uses `kill(PID, 0)`: success and `EPERM` (the process exists
//!   but belongs to another user) are alive, `ESRCH` is dead, and any other
//!   probe error is conservatively alive/unknown. PID `0` is never alive.
//! - `Current_Created_At::Fn() -> Option<u64>`: this process's creation time in
//!   epoch milliseconds (Windows `GetProcessTimes`; Linux `/proc/self/stat`
//!   with `/proc/stat` `btime`; macOS `proc_pidinfo(PROC_PIDTBSDINFO)`; other
//!   platforms `None`, which makes callers refuse an unverified sweep).
//! - `Working_Directory::Fn(PID) -> Option<String>`: live current working
//!   directory: Linux reads the `/proc/<PID>/cwd` symlink target; macOS queries
//!   `proc_pidinfo(PROC_PIDVNODEPATHINFO)` and flattens `pvi_cdir.vip_path`;
//!   PID `0`, unsupported platforms (including Windows) or a failed read return
//!   `None`.
//! - Pure helpers `Collect_Descendants::Fn`, `File_Time_To_Unix_Millis::Fn` and
//!   Unix-only `Unix::Is_Alive_From_Error::Fn` carry the ownership logic with
//!   no OS calls so they can be compiled and tested in isolation;
//!   `Windows_Epoch_Difference::Const` is the FILETIME/Unix epoch offset.
//! - `Windows` and `Unix`: the per-platform implementations behind these
//!   dispatchers and the lease helpers.
//!
//! ## Limits
//!
//! - Windows `Terminate_Tree` cannot enumerate a process tree that no longer
//!   has a live parent link, and `CreateToolhelp32Snapshot` is a snapshot:
//!   processes spawned after it are not included. Owned children do not rely on
//!   the snapshot because the job object owns the whole tree.
//! - `Observe` cannot verify protected processes or processes whose command
//!   line/creation time is unreadable; those are `Unverified` and never
//!   terminated. IPv6 listeners are discovered on Windows only; Linux `/proc`
//!   parsing is Linux-only; other Unix platforms report no listeners, their
//!   `Observe` reports no `Created_At` (candidates stay `Unverified`) and
//!   depends on the `ps` executable (missing `ps` yields `Observed::Missing`),
//!   so the sweep remains a safe no-op.
//! - `Is_Alive` can report an unreaped zombie as alive on Unix, and any Unix
//!   probe failure other than `ESRCH` (including `EPERM`) is conservatively
//!   alive/unknown; `Terminate_Tree` is bounded by `Grace` regardless.
//! - `Working_Directory` answers on Linux and macOS only; Windows and other
//!   Unix platforms return `None` (documented owner gap: no PEB read or `lsof`
//!   ABI is introduced), so callers keep their own fallback.
//!
//! Schema index: this file declares its children; `Observe`, `Is_Alive`,
//! `Terminate_Tree`, `Current_Created_At`, `Working_Directory` are the
//! cross-platform dispatchers,
//! `Collect_Descendants`, `File_Time_To_Unix_Millis` and
//! `Windows_Epoch_Difference` are pure helpers and `Windows`, `Unix` own the
//! platform backends.

pub mod Collect_Descendants;

pub mod Current_Created_At;

pub mod File_Time_To_Unix_Millis;

pub mod Is_Alive;

pub mod Observe;

pub mod Terminate_Tree;

pub mod Unix;

pub mod Windows;

pub mod Windows_Epoch_Difference;

pub mod Working_Directory;
