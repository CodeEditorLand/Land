//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Stream_Correlated_Logs_And_Settle_Natural_Exit: stream correlated logs and settle on natural exit

#[tokio::test]
async fn Fn() {
	let Events = Arc::new(Standard_Mutex::new(Vec::new()));

	let Specification = ChildSpecification::New(
		"supervisor-test-echo",
		Echo_Command("hello-supervisor"),
	)
	.With_Event_Sink(Collecting_Sink(&Events));

	let Handle = Start(Specification).await.expect("echo spawns");

	Handle.Wait_Stopped().await;

	let Recorded = Events
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner())
		.clone();

	let Spawned = Recorded
		.iter()
		.find_map(|Event| {
			match Event {
				Supervisor_Event::Spawned {
					Name,
					PID,
					Generation,
					Correlation,
					..
				} => {
					Some((
						Name.clone(),
						*PID,
						*Generation,
						Correlation.clone(),
					))
				},

				_ => None,
			}
		})
		.expect("spawn event");

	assert_eq!(Spawned.0, "supervisor-test-echo");

	assert_eq!(Spawned.2, 1);

	assert_eq!(Spawned.3, "supervisor-test-echo#g1");

	let Logs: Vec<Log_Record> = Recorded
		.iter()
		.filter_map(|Event| {
			match Event {
				Supervisor_Event::Log(Record) => Some(Record.clone()),

				_ => None,
			}
		})
		.collect();

	assert!(Logs.iter().any(|Record| {
		Record.Line.contains("hello-supervisor")
			&& Record.Correlation == "supervisor-test-echo#g1"
	}));

	assert!(Recorded.iter().any(|Event| {
		matches!(Event, Supervisor_Event::Exited { ExitCode: Some(0), .. })
	}));

	let Snapshot = Handle.Snapshot();

	assert_eq!(Snapshot.Phase, Phase::Stopped);

	assert_eq!(Snapshot.PID, None);

	assert!(Snapshot.Last_Exit.is_some());

	assert!(!Is_Running("supervisor-test-echo"));
}

use std::sync::{Arc, Mutex as Standard_Mutex};

use crate::Platform::Process::Supervisor::{
	ChildSpecification,
	Log_Record,
	Phase,
	Supervisor_Event,
};
use crate::Platform::Process::Supervisor::Runtime::Query::Is_Running::Fn as Is_Running;
use crate::Platform::Process::Supervisor::Runtime::Start::Fn as Start;

use super::Collecting_Sink::Fn as Collecting_Sink;
use super::Echo_Command::Fn as Echo_Command;
