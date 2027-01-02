//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Begin_Restart: atomically ask to begin a respawn

/// Atomically asks to begin a respawn of `Name`.
pub fn Fn(Name: &str) -> Restart_Begin {
	Lock(&Entry(Name).State).Begin_Restart()
}

use crate::Platform::Process::Supervisor::Restart_Begin;

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
