//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Probe_Readiness: poll the declarative readiness probe until ready, cancelled or expired

/// Polls the declarative readiness probe until ready, cancelled or expired.
pub(in crate::Platform::Process::Supervisor::Runtime) async fn Fn(
	Inner: Arc<Supervisor_Inner>,

	Specification: ChildSpecification,

	Cancel: Cancellation,

	Sink: Event_Sink,

	PID: u32,

	Generation: u32,
) {
	let Probe = Specification.Readiness.clone();

	let Timeout = Probe.Timeout();

	let Interval = Probe.Interval();

	let Deadline = tokio::time::Instant::now() + Timeout;

	let mut Last_Error = String::from("no response");

	loop {
		if Cancel.Is_Cancelled() {
			return;
		}

		{
			let State = Lock(&Inner.State);

			if State.Generation != Generation || State.Phase != Phase::Starting
			{
				return;
			}
		}

		match Probe.Check().await {
			Ok(()) => {
				let Now = tokio::time::Instant::now();

				let Accepted = {
					let mut State = Lock(&Inner.State);

					if State.Generation == Generation
						&& State.Phase == Phase::Starting
					{
						State.Note_Ready(Now)
					} else {
						false
					}
				};

				if Accepted {
					Sink(Supervisor_Event::Ready {
						Name: Specification.Name.clone(),

						PID,

						Generation,
					});

					Inner.Changed.notify_waiters();
				}

				return;
			},

			Err(Message) => {
				Last_Error = Message;
			},
		}

		if tokio::time::Instant::now() >= Deadline {
			let Failed = {
				let mut State = Lock(&Inner.State);

				State.Note_Readiness_Failed(Last_Error.clone())
			};

			if Failed {
				Sink(Supervisor_Event::Readiness_Failed {
					Name: Specification.Name.clone(),

					PID,

					Generation,

					Timeout,

					Last_Error: Last_Error.clone(),
				});

				let _ = Registry::Release_PID::Fn(&Specification.Name, PID);

				Cancel.Cancel();

				Inner.Changed.notify_waiters();
			}

			return;
		}

		tokio::select! {
			_ = Cancel.Wait() => return,

			_ = tokio::time::sleep(Interval.max(Duration::from_millis(1))) => {},
		}
	}
}

use std::{sync::Arc, time::Duration};

use crate::{
	Platform::Process::{
		Ownership::Registry,
		Supervisor::{
			Child_Specification::ChildSpecification,
			Supervisor_Event::Event_Sink,
			Supervisor_State::Phase,
			Runtime::State::{
				Lock::Fn as Lock,
				Supervisor_Inner::Struct as Supervisor_Inner,
			},
			Supervisor_Event::Supervisor_Event,
		},
	},
	Time::Scope::Scope as Cancellation,
};
