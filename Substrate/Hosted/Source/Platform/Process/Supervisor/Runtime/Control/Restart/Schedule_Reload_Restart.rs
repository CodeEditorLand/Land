//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Restart::Schedule_Reload_Restart: queue a reload respawn after a delay

/// Queues a reload respawn of `Name` after `Delay` and emits
/// `Restart_Scheduled` through the last installed sink.
pub fn Fn(Name: &str, Delay: Duration) {
	let Inner = Entry(Name);

	let Now = tokio::time::Instant::now();

	let (Decision, Sink) = {
		let mut State = Lock(&Inner.State);

		let Decision = State.Schedule_Reload_Restart(Delay, Now);

		let Sink = Lock(&Inner.Sink).clone();

		(Decision, Sink)
	};

	if let Restart_Decision::Restart_After { Attempt, Delay } = Decision {
		if let Some(Sink) = Sink {
			Sink(Supervisor_Event::Restart_Scheduled {
				Name: Name.to_string(),

				Attempt,

				Delay,
			});
		}

		super::super::super::Respawn::Deliver(&Inner, Delay);
	}

	Inner.Changed.notify_waiters();
}

use std::time::Duration;

use crate::Platform::Process::Supervisor::{
	Restart_Policy::Restart_Decision,
	Runtime::State::{Entry::Fn as Entry, Lock::Fn as Lock},
	Supervisor_Event::Supervisor_Event,
};
