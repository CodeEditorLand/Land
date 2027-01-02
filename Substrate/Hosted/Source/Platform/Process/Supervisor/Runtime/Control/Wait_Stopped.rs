//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Wait_Stopped: wait until the named supervisor has settled

/// Waits until the named supervisor has settled.
pub async fn Fn(Name: &str) {
	if let Some(Inner) = Lookup(Name) {
		Wait_Stopped_Inner(&Inner).await;
	}
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Wait_Stopped_Inner::Fn as Wait_Stopped_Inner;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;
