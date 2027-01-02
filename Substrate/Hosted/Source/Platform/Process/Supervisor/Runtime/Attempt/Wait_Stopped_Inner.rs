//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Wait_Stopped_Inner: wait until the named supervisor leaves every active or backoff phase

/// Waits until the named supervisor leaves every active or backoff phase.
pub(in crate::Platform::Process::Supervisor::Runtime) async fn Fn(Inner: &Arc<Supervisor_Inner>) {
	loop {
		let Notified = Inner.Changed.notified();

		tokio::pin!(Notified);

		Notified.as_mut().enable();

		{
			let State = Lock(&Inner.State);

			if !matches!(
				State.Phase,
				Phase::Starting
					| Phase::Ready
					| Phase::Stopping
					| Phase::Backing_Off
			) {
				return;
			}
		}

		Notified.await;
	}
}

use std::sync::Arc;

use crate::Platform::Process::Supervisor::Phase;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner::Struct as Supervisor_Inner;
