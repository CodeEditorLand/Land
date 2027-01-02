//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Prepare_Reload_Restart: clear suppression and arm one forced reload restart

/// Clears suppression and arms one forced reload restart for `Name`.
pub fn Fn(Name: &str) {
	Lock(&Entry(Name).State).Prepare_Reload_Restart();
}

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
