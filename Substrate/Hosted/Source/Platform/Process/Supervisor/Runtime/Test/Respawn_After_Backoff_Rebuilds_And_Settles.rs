//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Respawn_After_Backoff_Rebuilds_And_Settles: natural exit backoff drives one rebuild

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-respawn-rebuild";

	let Events = Arc::new(Standard_Mutex::new(Vec::new()));

	let Rebuilds = Arc::new(AtomicUsize::new(0));

	let Rebuild: Rebuild = Arc::new({
		let Events = Arc::clone(&Events);

		let Rebuilds = Arc::clone(&Rebuilds);

		move || -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
			Rebuilds.fetch_add(1, Ordering::SeqCst);

			let Specification =
				ChildSpecification::New(Name, Echo_Command("rebuilt"))
					.With_Event_Sink(Collecting_Sink(&Events));

			Box::pin(async move {
				Start(Specification)
					.await
					.map(|_Handle| ())
					.map_err(|Error| Error.to_string())
			})
		}
	});

	let Specification = ChildSpecification::New(Name, Echo_Command("first"))
		.With_Restart(Restart_Policy::Backoff {
			Initial: Duration::from_millis(50),

			Maximum: Duration::from_millis(100),

			Maximum_Attempts: 3,

			Quiet_Window: Duration::from_secs(1),

			Reset_On_Start: false,
		})
		.With_Event_Sink(Collecting_Sink(&Events))
		.With_Respawn(Rebuild);

	let _Handle = Start(Specification).await.expect("first echo spawns");

	let Recorded = Await_Events(&Events, |Recorded| {
		let Settled = Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Respawn_Settled { Success: true, .. }
			)
		});

		let Refused = Recorded.iter().any(|Event| {
			matches!(
				Event,
				Supervisor_Event::Restart_Refused {
					Reason: Restart_Refusal::Policy_Never,
					..
				}
			)
		});

		Settled && Refused
	})
	.await;

	assert_eq!(Rebuilds.load(Ordering::SeqCst), 1);

	assert!(Recorded.iter().any(|Event| {
		matches!(
			Event,
			Supervisor_Event::Respawn_Started { Name: Event_Name, .. }
			if Event_Name.as_str() == Name
		)
	}));

	assert!(Recorded.iter().any(|Event| {
		matches!(
			Event,
			Supervisor_Event::Respawn_Settled { Success: true, .. }
		)
	}));

	let Spawned: Vec<u32> = Recorded
		.iter()
		.filter_map(|Event| {
			match Event {
				Supervisor_Event::Spawned {
					Name: Event_Name,
					Generation,
					..
				} if Event_Name.as_str() == Name => Some(*Generation),

				_ => None,
			}
		})
		.collect();

	assert_eq!(Spawned, vec![1, 2]);

	End_Restart_Settled(Name, 0).await;

	let Snapshot = Snapshot(Name).expect("respawn name stays in the table");

	assert_eq!(Snapshot.Phase, Phase::Stopped);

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
	Child_Specification::ChildSpecification, Supervisor_State::Phase, Respawn::Rebuild, Restart_Policy::Restart_Policy, Restart_Policy::Restart_Refusal,
	Supervisor_Event::Supervisor_Event,
	Runtime::{
		Query::Snapshot::Fn as Snapshot,
		Start::Fn as Start,
	},
};
use super::{
	Await_Events::{End_Restart_Settled, Fn as Await_Events},
	Collecting_Sink::Fn as Collecting_Sink,
	Echo_Command::Fn as Echo_Command,
};
