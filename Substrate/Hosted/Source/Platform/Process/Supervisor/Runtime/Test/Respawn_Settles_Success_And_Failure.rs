//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Respawn_Settles_Success_And_Failure: respawn settlement resets the budget only on success

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-respawn-success";

	let Inner = Entry(Name);

	let Events = Arc::new(Standard_Mutex::new(Vec::new()));

	*Lock(&Inner.Sink) = Some(Collecting_Sink(&Events));

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Attempts = 3;

		State.Restart_Suppressed = false;

		State.Restart_In_Progress = false;
	}

	let Calls = Arc::new(AtomicUsize::new(0));

	let Count = Arc::clone(&Calls);

	let Rebuild: Rebuild =
		Arc::new(move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			Count.fetch_add(1, Ordering::SeqCst);

			Box::pin(async { Ok::<(), String>(()) })
		});

	Install(Arc::clone(&Inner), Rebuild);

	Deliver(&Inner, Duration::from_millis(1));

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

	assert!(Recorded.iter().any(|Event| {
		matches!(Event, Supervisor_Event::Respawn_Started { .. })
	}));

	End_Restart_Settled(Name, 0).await;

	let Snapshot = Snapshot(Name).expect("successful name stays in the table");

	assert_eq!(Snapshot.Restart_Attempts, 0);

	assert!(!Snapshot.Restart_In_Progress);

	let Failed_Name = "supervisor-test-respawn-failure";

	let Failed_Inner = Entry(Failed_Name);

	let Failed_Events = Arc::new(Standard_Mutex::new(Vec::new()));

	*Lock(&Failed_Inner.Sink) = Some(Collecting_Sink(&Failed_Events));

	{
		let mut State = Lock(&Failed_Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Attempts = 2;

		State.Restart_Suppressed = false;

		State.Restart_In_Progress = false;
	}

	let Failed_Calls = Arc::new(AtomicUsize::new(0));

	let Failed_Count = Arc::clone(&Failed_Calls);

	let Failed_Rebuild: Rebuild =
		Arc::new(move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			Failed_Count.fetch_add(1, Ordering::SeqCst);

			Box::pin(async { Err::<(), String>("rebuild boom".to_string()) })
		});

	Install(Arc::clone(&Failed_Inner), Failed_Rebuild);

	Deliver(&Failed_Inner, Duration::from_millis(1));

	Await_Events(&Failed_Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Settled {
					Success: false,
					Message,
					..
				} if Message.as_str() == "rebuild boom"
			)
		})
	})
	.await;

	assert_eq!(Failed_Calls.load(Ordering::SeqCst), 1);

	End_Restart_Settled(Failed_Name, 2).await;

	let Snapshot =
		Snapshot(Failed_Name).expect("failed name stays in the table");

	assert_eq!(Snapshot.Restart_Attempts, 2);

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
