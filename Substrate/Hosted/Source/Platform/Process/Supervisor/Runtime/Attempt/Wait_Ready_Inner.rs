//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Wait_Ready_Inner: wait until the named generation is ready or terminally settled

/// Waits until the named generation is ready or terminally settled.
pub(in crate::Platform::Process::Supervisor::Runtime) async fn Fn(
	Inner: &Arc<Supervisor_Inner>,
) -> Result<(), Readiness_Failure> {
	loop {
		let Notified = Inner.Changed.notified();

		tokio::pin!(Notified);

		Notified.as_mut().enable();

		{
			let State = Lock(&Inner.State);

			match State.Phase {
				Phase::Ready => return Ok(()),

				Phase::Starting => {},

				_ => {
					let Last_Error =
						State.Last_Error.clone().unwrap_or_else(|| {
							if matches!(
								State.Readiness,
								Readiness_State::Failed
							) {
								String::from("readiness failed")
							} else {
								String::from("process ended before readiness")
							}
						});

					return Err(Readiness_Failure {
						Timeout: State.Readiness_Timeout,

						Last_Error,
					});
				},
			}
		}

		Notified.await;
	}
}

use std::sync::Arc;

use crate::Platform::Process::Supervisor::{Phase, Readiness_Failure, Readiness_State};
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner::Struct as Supervisor_Inner;
