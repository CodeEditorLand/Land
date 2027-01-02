//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::Wait_Stopped: wait until settled

impl super::Struct {
	/// Waits until the named supervisor is settled (`Stopped`, `Failed` or
	/// `Idle`).
	pub async fn Wait_Stopped(&self) { Wait_Stopped_Inner(&self.Inner).await; }
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Wait_Stopped_Inner::Fn as Wait_Stopped_Inner;
