//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Schedule_Reload_Restart_Delivers_One_Respawn: reload scheduling delivers one delayed respawn

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-respawn-reload";

	let Inner = Entry(Name);

	let Events = Arc::new(Standard_Mutex::new(Vec::new()));

	*Lock(&Inner.Sink) = Some(Collecting_Sink(&Events));

	let Calls = Arc::new(AtomicUsize::new(0));

	let Count = Arc::clone(&Calls);

	let Rebuild: Rebuild =
		Arc::new(move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			Count.fetch_add(1, Ordering::SeqCst);

			Box::pin(async { Ok::<(), String>(()) })
		});

	Install(Arc::clone(&Inner), Rebuild);

	Schedule_Reload_Restart(Name, Duration::from_millis(1));

	let Recorded = Await_Events(&Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Settled { Success: true, .. }
			)
		})
	})
	.await;

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		Recorded
			.iter()
			.filter(|Event| matches!(
				Event,
				Supervisor_Event::Restart_Scheduled { .. }
			))
			.count(),
		1
	);

	assert_eq!(
		Recorded
			.iter()
			.filter(|Event| matches!(
				Event,
				Supervisor_Event::Respawn_Started { .. }
			))
			.count(),
		1
	);

	assert!(!Recorded.iter().any(|Event| matches!(
		Event,
		Supervisor_Event::Respawn_Skipped { .. }
	)));

	End_Restart_Settled(Name, 0).await;

	let Snapshot = Snapshot(Name).expect("reload name stays in the table");

	assert_eq!(Snapshot.Restart_Attempts, 0);

	assert!(!Snapshot.Restart_In_Progress);
}

use std::{
	future::Future,
	pin::Pin,
	sync::{
		Arc, Mutex as Standard_Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use crate::Platform::Process::Supervisor::{
	Respawn::Rebuild, Supervisor_Event::Supervisor_Event,
	Runtime::{
		Control::Restart::Schedule_Reload_Restart::Fn as Schedule_Reload_Restart,
		Query::Snapshot::Fn as Snapshot,
		Respawn::{Deliver, Install},
		State::{Entry::Fn as Entry, Lock::Fn as Lock},
	},
};
use super::{
	Await_Events::{End_Restart_Settled, Fn as Await_Events},
	Collecting_Sink::Fn as Collecting_Sink,
};
