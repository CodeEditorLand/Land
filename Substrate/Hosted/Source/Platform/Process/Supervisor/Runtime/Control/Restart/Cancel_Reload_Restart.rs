//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Cancel_Reload_Restart: drop a failed reload's one-shot force request

/// Drops a failed reload's one-shot force request for `Name`.
pub fn Fn(Name: &str) {
	Lock(&Entry(Name).State).Cancel_Reload_Restart();
}

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
