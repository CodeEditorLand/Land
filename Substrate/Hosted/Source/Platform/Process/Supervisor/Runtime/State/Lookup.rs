//! # Hosted::Platform::Process::Supervisor::Runtime::State::Lookup: return the named supervisor when it exists

/// Returns the named supervisor when it has ever been started or controlled.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn(
	Name: &str,
) -> Option<Arc<Supervisor_Inner>> {
	Lock(&super::Table::Const).get(Name).map(Arc::clone)
}

use std::sync::Arc;

use super::Lock::Fn as Lock;
use super::Supervisor_Inner::Struct as Supervisor_Inner;
