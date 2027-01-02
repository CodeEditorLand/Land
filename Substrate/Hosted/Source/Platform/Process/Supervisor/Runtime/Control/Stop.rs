//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Stop: synchronously request stop of a named supervisor

/// Synchronously requests stop of a named supervisor's active child.
pub fn Fn(Name: &str) -> bool {
	match Lookup(Name) {
		Some(Inner) => {
			Request_Stop_Inner(&Inner);

			true
		},

		None => false,
	}
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Request_Stop_Inner::Fn as Request_Stop_Inner;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;
