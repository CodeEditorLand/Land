//! # Hosted::Platform::Process::Supervisor::Runtime::State::Lookup_All: every named supervisor entry

/// Snapshot of every named supervisor entry.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn() -> Vec<Arc<Supervisor_Inner>> {
	Lock(&super::Table::Const).values().map(Arc::clone).collect()
}

use std::sync::Arc;

use super::Lock::Fn as Lock;
use super::Supervisor_Inner::Struct as Supervisor_Inner;
