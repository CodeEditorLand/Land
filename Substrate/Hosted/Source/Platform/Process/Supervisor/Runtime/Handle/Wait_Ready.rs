//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::Wait_Ready: wait for readiness or terminal failure

impl super::Struct {
	/// Waits until the current generation is ready or terminally failed.
	pub async fn Wait_Ready(&self) -> Result<(), Readiness_Failure> {
		Wait_Ready_Inner(&self.Inner).await
	}
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Wait_Ready_Inner::Fn as Wait_Ready_Inner;

use crate::Platform::Process::Supervisor::Readiness_Failure;
