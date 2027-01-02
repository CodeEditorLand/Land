//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Respawn_Skips_Suppressed_Running_And_In_Progress: a due respawn is skipped by its guards

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-respawn-skips";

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

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Suppressed = true;

		State.Restart_In_Progress = false;
	}

	Deliver(&Inner, Duration::from_millis(1));

	Await_Events(&Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Skipped {
					Reason: Respawn_Skip::Suppressed,
					..
				}
			)
		})
	})
	.await;

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Ready;

		State.Restart_Suppressed = false;

		State.Restart_In_Progress = false;
	}

	Deliver(&Inner, Duration::from_millis(1));

	Await_Events(&Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Skipped {
					Reason: Respawn_Skip::Running,
					..
				}
			)
		})
	})
	.await;

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Suppressed = false;

		State.Restart_In_Progress = true;
	}

	Deliver(&Inner, Duration::from_millis(1));

	Await_Events(&Events, |Recorded| {
		Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Skipped {
					Reason: Respawn_Skip::In_Progress,
					..
				}
			)
		})
	})
	.await;

	assert_eq!(Calls.load(Ordering::SeqCst), 0);

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Stopped;

		State.Restart_Suppressed = true;

		State.Restart_In_Progress = false;
	}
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
	Supervisor_State::Phase, Respawn::Rebuild, Respawn::Respawn_Skip, Supervisor_Event::Supervisor_Event,
	Runtime::{
		Respawn::{Deliver, Install},
		State::{Entry::Fn as Entry, Lock::Fn as Lock},
	},
};
use super::{
	Await_Events::Fn as Await_Events,
	Collecting_Sink::Fn as Collecting_Sink,
};
