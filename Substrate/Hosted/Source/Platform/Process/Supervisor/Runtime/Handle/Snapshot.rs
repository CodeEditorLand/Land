//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::Snapshot: typed snapshot of the named supervisor state

impl super::Struct {
	/// Typed snapshot of the named supervisor state.
	pub fn Snapshot(&self) -> Supervisor_Snapshot {
		Lock(&self.Inner.State).Snapshot()
	}
}

use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;

use crate::Platform::Process::Supervisor::Supervisor_Snapshot;
