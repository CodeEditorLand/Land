//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::PID: direct child PID while running

impl super::Struct {
	/// Direct child PID while running.
	pub fn PID(&self) -> Option<u32> { Lock(&self.Inner.State).PID }
}

use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
