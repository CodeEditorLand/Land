//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::End_Restart: finish a respawn attempt

/// Finishes a respawn attempt of `Name`.
pub fn Fn(Name: &str, Success: bool) {
	Lock(&Entry(Name).State).End_Restart(Success);
}

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
