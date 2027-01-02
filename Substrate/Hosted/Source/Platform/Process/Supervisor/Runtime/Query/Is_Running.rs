//! # Hosted::Platform::Process::Supervisor::Runtime::Query::Is_Running: whether a named supervisor has an observable child

/// Whether a named supervisor currently has an observable child.
pub fn Fn(Name: &str) -> bool {
	Lookup(Name).map(|Inner| Lock(&Inner.State).Is_Running()).unwrap_or(false)
}

use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;
