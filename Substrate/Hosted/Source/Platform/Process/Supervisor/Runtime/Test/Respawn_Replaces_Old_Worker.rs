//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Respawn_Replaces_Old_Worker: installing a rebuild closes the previous worker

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-respawn-replace";

	let Inner = Entry(Name);

	let Events = Arc::new(Standard_Mutex::new(Vec::new()));

	*Lock(&Inner.Sink) = Some(Collecting_Sink(&Events));

	let Old_Calls = Arc::new(AtomicUsize::new(0));

	let Old_Count = Arc::clone(&Old_Calls);

	let Old_Rebuild: Rebuild =
		Arc::new(move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			Old_Count.fetch_add(1, Ordering::SeqCst);

			Box::pin(async { Ok::<(), String>(()) })
		});

	Install(Arc::clone(&Inner), Old_Rebuild);

	let New_Calls = Arc::new(AtomicUsize::new(0));

	let New_Count = Arc::clone(&New_Calls);

	let New_Rebuild: Rebuild =
		Arc::new(move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			New_Count.fetch_add(1, Ordering::SeqCst);

			Box::pin(async { Ok::<(), String>(()) })
		});

	Install(Arc::clone(&Inner), New_Rebuild);

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Suppressed = false;

		State.Restart_In_Progress = false;
	}

	Deliver(&Inner, Duration::from_millis(1));

	Await_Events(&Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Settled { Success: true, .. }
			)
		})
	})
	.await;

	assert_eq!(Old_Calls.load(Ordering::SeqCst), 0);

	assert_eq!(New_Calls.load(Ordering::SeqCst), 1);

	End_Restart_Settled(Name, 0).await;

	let Snapshot = Snapshot(Name).expect("replaced name stays in the table");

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
	Supervisor_State::Phase, Respawn::Rebuild, Supervisor_Event::Supervisor_Event,
	Runtime::{
		Query::Snapshot::Fn as Snapshot,
		Respawn::{Deliver, Install},
		State::{Entry::Fn as Entry, Lock::Fn as Lock},
	},
};
use super::{
	Await_Events::{End_Restart_Settled, Fn as Await_Events},
	Collecting_Sink::Fn as Collecting_Sink,
};
