//! # Hosted::Platform::Process::Native::Unix: Unix process probes, tree termination and listener discovery
//!
//! ## Contract
//!
//! - `Is_Alive_From_Error::Fn(Error) -> bool`: pure mapping of a failed
//!   `kill(..., 0)` probe: `EPERM` is alive, `ESRCH` is dead, any other error
//!   is conservatively alive.
//! - `Probe_Alive::Fn`, `Is_Alive::Fn`: probe a Unix PID or negative process
//!   group with `kill(..., 0)`; PID zero is never alive.
//! - `Terminate_Tree::Fn(PID, Grace) -> usize`: signals the Unix process
//!   group/PID and its descendants with `SIGTERM`, waits up to `Grace`, then
//!   sends `SIGKILL`.
//! - `Descendants_Of::Fn(PID) -> Vec<u32>`: Linux descendant PIDs from
//!   `/proc/<pid>/stat` parent fields; non-Linux Unix returns empty.
//! - `Observe::Fn(PID) -> Observed`: reads image, command line and creation
//!   time from `/proc/<pid>` on Linux; other Unix platforms read
//!   `ps -p PID -o args=` through `Hosted::Process::Run::Block` (documented
//!   fallback) and report the first token as `Image`, the full line as
//!   `Command_Line` and no `Created_At`.
//! - `Process_Created_At::Fn(PID) -> Option<u64>`: Linux process start time
//!   from `/proc/<pid>/stat` plus `/proc/stat` `btime`.
//! - `Listener_PIDs::Fn(Port) -> Vec<u32>`: Linux listening PIDs from
//!   `/proc/net/tcp{,6}` socket inodes matched against `/proc/<pid>/fd` links.
//!
//! ## Limits
//!
//! - `/proc` parsing is Linux-only; other Unix platforms report no listeners
//!   and no creation time, and their `Observe` depends on the `ps` executable
//!   (missing `ps` yields `Observed::Missing`; safe no-op sweep).
//!
//! Schema index: this file declares its children; each child owns one Unix
//! helper.

#[cfg(unix)]
pub mod Descendants_Of;

#[cfg(unix)]
pub mod Is_Alive;

#[cfg(unix)]
pub mod Is_Alive_From_Error;

#[cfg(target_os = "linux")]
pub mod Listener_PIDs;

#[cfg(unix)]
pub mod Observe;

#[cfg(unix)]
pub mod Probe_Alive;

#[cfg(target_os = "linux")]
pub mod Process_Created_At;

#[cfg(unix)]
pub mod Terminate_Tree;
