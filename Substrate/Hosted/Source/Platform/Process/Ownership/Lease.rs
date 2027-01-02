//! # Hosted::Platform::Process::Ownership::Lease: one owned or detached process lease
//!
//! ## Contract
//!
//! - `Struct::Attach(PID, Policy, Grace)` / `Struct::Attach_Limited(PID,
//!   Policy, Grace, Limits) -> Result<Struct, String>`: on Windows an `Owned`
//!   lease creates a Job Object, sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` plus
//!   the optional `Ownership::Limits` restrictions (memory caps, hard CPU rate,
//!   die-on-unhandled-exception; none for the plain three-argument `Attach`),
//!   assigns `PID` to it and retains the job handle for the lifetime of the
//!   lease, so closing the handle (drop, release, process exit, crash or
//!   `TerminateProcess`) kills every process still in the job. On Unix an
//!   `Owned` lease terminates the process group (or the direct PID when no
//!   group with that id exists) with `SIGTERM`, `Grace`, then `SIGKILL`;
//!   pre-exec Unix policy lives on `Hosted::Process::Specification::Specification`. `Detached`
//!   records only the PID and ignores limits.
//! - `Struct::Terminate(&self)`: immediate whole-tree termination for an owned
//!   lease (`TerminateJobObject` on Windows; group/PID `SIGKILL` after grace on
//!   Unix). Dropping an owned lease releases it: on Windows closing the job
//!   handle is the kill-on-close signal; on Unix it runs the same termination.
//! - `Struct::Usage(&self) -> Usage`: aggregate CPU time and peak working set
//!   accounted to the lease's Windows job object (including terminated
//!   descendants) when the platform exposes job accounting; `None` fields
//!   elsewhere.
//! - `Struct::{PID, Policy, Grace, Is_Detached, Is_Enforced}`: accessors;
//!   `Is_Detached` reports whether the process may outlive the host and
//!   `Is_Enforced` whether the lease holds a Windows kill-on-close job handle
//!   or an owned Unix process.
//!
//! ## Limits
//!
//! - Windows job assignment happens immediately after spawn; a descendant
//!   created before `AssignProcessToJobObject` can escape the job.
//!
//! Schema index: this file defines the lease record and declares its method
//! leaves.

/// One owned or detached process lease.
///
/// Dropping an owned lease releases it: on Windows the retained job handle is
/// closed, which triggers `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`; on Unix the
/// process group is terminated. A detached lease is only a PID record.
pub struct Struct {
	PID: u32,

	Policy: super::Policy::Enum,

	Grace: Duration,

	#[cfg(windows)]
	Job: usize,
}

pub mod Attach;

pub mod Grace;

pub mod ImplDrop;

pub mod Is_Detached;

pub mod Is_Enforced;

pub mod PID;

pub mod Policy;

pub mod Terminate;

pub mod Usage;

use std::time::Duration;
