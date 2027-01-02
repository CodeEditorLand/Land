//! # Hosted::Platform::Process::Supervisor::Runtime::Query::Handle: handle of a named supervisor that exists in the table

/// Returns the handle of a named supervisor that exists in the table.
pub fn Fn(Name: &str) -> Option<Handle> {
	Lookup(Name).map(|Inner| Handle { Inner })
}

use crate::Platform::Process::Supervisor::Runtime::Handle::Struct as Handle;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;
