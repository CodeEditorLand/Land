//! # Hosted::Platform::Process::Supervisor::Runtime::Query::Snapshot: typed snapshot of a named supervisor when it exists

/// Typed snapshot of a named supervisor, when it exists.
pub fn Fn(Name: &str) -> Option<Supervisor_Snapshot> {
	Lookup(Name).map(|Inner| Lock(&Inner.State).Snapshot())
}

use crate::Platform::Process::Supervisor::{
	Runtime::State::{Lock::Fn as Lock, Lookup::Fn as Lookup},
	Supervisor_State::Supervisor_Snapshot,
};
