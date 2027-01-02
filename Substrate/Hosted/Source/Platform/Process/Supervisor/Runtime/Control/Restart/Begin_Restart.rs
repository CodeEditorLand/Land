//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Begin_Restart: atomically ask to begin a respawn

/// Atomically asks to begin a respawn of `Name`.
pub fn Fn(Name: &str) -> Restart_Begin {
	Lock(&Entry(Name).State).Begin_Restart()
}

use crate::Platform::Process::Supervisor::{
	Restart_Policy::Restart_Begin,
	Runtime::State::{Entry::Fn as Entry, Lock::Fn as Lock},
};
