//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Allow_Restart: re-enable automatic restarts and reset the budget

/// Re-enables automatic restarts and resets the budget for `Name`.
pub fn Fn(Name: &str) { Lock(&Entry(Name).State).Allow_Restart(); }

use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
