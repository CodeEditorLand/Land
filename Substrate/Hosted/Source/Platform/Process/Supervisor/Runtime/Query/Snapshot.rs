//! # Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot: typed snapshot of a named supervisor when it exists

/// Typed snapshot of a named supervisor, when it exists.
pub fn Fn(Name: &str) -> Option<Supervisor_Snapshot> {
	Lookup(Name).map(|Inner| Lock(&Inner.State).Snapshot())
}

use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;

use crate::Platform::Process::Supervisor::Supervisor_Snapshot;
