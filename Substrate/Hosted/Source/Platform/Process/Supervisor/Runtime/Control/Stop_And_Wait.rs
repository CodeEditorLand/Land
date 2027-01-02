//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Stop_And_Wait: request stop and wait up to the settle bound

/// Requests stop and waits up to the settle bound for one named child.
pub async fn Fn(Name: &str) -> bool {
	match Lookup(Name) {
		Some(Inner) => {
			Request_Stop_Inner(&Inner);

			let _ =
				tokio::time::timeout(Limit::Stop_Settle::Const, Wait_Stopped_Inner(&Inner))
					.await;

			true
		},

		None => false,
	}
}

use crate::Platform::Process::Supervisor::Runtime::Attempt::Request_Stop_Inner::Fn as Request_Stop_Inner;
use crate::Platform::Process::Supervisor::Runtime::Attempt::Wait_Stopped_Inner::Fn as Wait_Stopped_Inner;
use crate::Platform::Process::Supervisor::Runtime::Limit;
use crate::Platform::Process::Supervisor::Runtime::State::Lookup::Fn as Lookup;
