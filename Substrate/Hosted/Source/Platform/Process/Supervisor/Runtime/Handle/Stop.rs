//! # Hosted::Platform::Process::Supervisor::Runtime::Handle::Stop: request stop and await settlement

impl super::Struct {
	/// Requests stop and awaits settlement.
	pub async fn Stop(&self) {
		Request_Stop_Inner(&self.Inner);

		Wait_Stopped_Inner(&self.Inner).await;
	}
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Request_Stop_Inner::Fn as Request_Stop_Inner;
use crate::Platform::Process::Supervisor::Runtime::Attempt::Wait_Stopped_Inner::Fn as Wait_Stopped_Inner;
