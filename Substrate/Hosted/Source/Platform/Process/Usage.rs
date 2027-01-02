//! # Hosted::Platform::Process::Usage: own-process and child CPU time and peak working set
//!
//! ## Contract
//!
//! - `Read::Fn() -> Struct::Struct`: returns the calling process's accumulated CPU
//!   time (user plus kernel, whole milliseconds) and peak resident memory (bytes)
//!   when the platform exposes them; unsupported fields are `None`.
//! - `Read_Children::Fn() -> Struct::Struct`: returns the aggregate CPU time and
//!   peak resident memory of reaped child processes when the platform exposes it
//!   (Unix `getrusage(RUSAGE_CHILDREN)`; `None` fields where no process-wide
//!   aggregate exists). CPU is cumulative, so callers subtract two snapshots;
//!   peak is the high-water mark across reaped children, not an isolated
//!   per-child peak.
//! - `Read_Job::Fn(Job) -> Struct::Struct`: Windows only; returns the aggregate CPU
//!   time and peak working set of every process assigned to the job object,
//!   including terminated descendants. Other targets return `None` fields.
//! - `Subtract::Fn(Before, After) -> Struct::Struct`: saturating CPU delta between
//!   two snapshots and the later high-water peak; `None` stays `None`.
//! - `Wait_Child::Fn(&mut Child) -> io::Result<(ExitStatus, Struct::Struct)>`:
//!   waits for one child and returns its usage: Windows attaches a temporary owned
//!   job lease and reads job accounting (falling back to the child handle), Unix
//!   takes a `Read_Children::Fn` snapshot around the wait, and other targets return
//!   `None` fields. The wait and exit status are returned unchanged.
//! - `Struct::Struct.CPU_Millis` is cumulative since process start, so callers
//!   compute a stage delta by subtracting two snapshots.
//!   `Struct::Struct.Peak_Memory_Bytes` is the process high-water mark since
//!   process start.
//! - Windows reads `GetProcessTimes` and `K32GetProcessMemoryInfo`; Unix reads
//!   `getrusage(RUSAGE_SELF)` (`ru_maxrss` is bytes on macOS and KiB on the other
//!   Unix targets); every other target returns `None` fields.
//!
//! ## Limits
//!
//! - `Read::Fn` is own process only; child usage is exposed by `Read_Children::Fn`,
//!   `Read_Job::Fn` and `Wait_Child::Fn` where the platform provides aggregate
//!   accounting.
//! - Unix child CPU includes reaped descendants; its peak is the maximum resident
//!   set of any reaped child, not a sum across concurrent children.
//! - Windows job accounting covers processes assigned after attachment; a
//!   descendant created before assignment is outside the job.
//! - CPU time is cumulative process CPU, not wall time.
//! - Peak memory is a high-water mark, not an isolated per-stage allocation peak.
//!
//! Schema index: this file declares its child leaves directly; `Platform` owns the
//! private per-OS probes and `Test` holds the unit tests.

pub mod Struct;

pub mod Read;

pub mod Read_Children;

#[cfg(windows)]
pub mod Read_Job;

pub mod Subtract;

#[cfg(not(target_family = "wasm"))]
pub mod Wait_Child;

mod Platform;

#[cfg(test)]
mod Test;
