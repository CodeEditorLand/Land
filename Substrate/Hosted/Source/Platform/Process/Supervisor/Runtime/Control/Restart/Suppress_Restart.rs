//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Suppress_Restart: mark the next exit as deliberate

/// Marks the next exit of `Name` as deliberate.
pub fn Fn(Name: &str) {
	Lock(&Entry(Name).State).Suppress_Restart();
}

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
