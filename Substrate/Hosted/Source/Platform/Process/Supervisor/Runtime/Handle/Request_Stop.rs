//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::Request_Stop: synchronously request stop

impl super::Struct {
	/// Synchronously requests stop of the active child or pending backoff.
	pub fn Request_Stop(&self) { Request_Stop_Inner(&self.Inner); }
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Request_Stop_Inner::Fn as Request_Stop_Inner;
