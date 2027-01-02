//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Await_Events: wait for a supervisor event predicate

/// Polls collected supervisor events until `Predicate` holds or five seconds elapse.
pub(super) async fn Fn(
	Events: &Arc<Standard_Mutex<Vec<Supervisor_Event>>>,

	Predicate: impl Fn(&[Supervisor_Event]) -> bool,
) -> Vec<Supervisor_Event> {
	let Deadline = tokio::time::Instant::now() + Duration::from_secs(5);

	loop {
		let Recorded = Events
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.clone();

		if Predicate(&Recorded) {
			return Recorded;
		}

		assert!(
			tokio::time::Instant::now() < Deadline,
			"timed out waiting for supervisor events: {Recorded:?}"
		);

		tokio::time::sleep(Duration::from_millis(10)).await;
	}
}

/// Polls the named snapshot until the respawn worker cleared its guard and
/// left the expected restart budget count.
pub(super) async fn End_Restart_Settled(Name: &str, Attempts: u32) {
	let Deadline = tokio::time::Instant::now() + Duration::from_secs(5);

	loop {
		let Settled = crate::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn(Name)
			.map(|Snapshot| {
				!Snapshot.Restart_In_Progress && Snapshot.Restart_Attempts == Attempts
			})
			.unwrap_or(false);

		if Settled {
			return;
		}

		assert!(
			tokio::time::Instant::now() < Deadline,
			"timed out waiting for End_Restart of {Name} (attempts expected {Attempts})"
		);

		tokio::time::sleep(Duration::from_millis(10)).await;
	}
}

use std::{
	sync::{Arc, Mutex as Standard_Mutex},
	time::Duration,
};

use crate::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event;
