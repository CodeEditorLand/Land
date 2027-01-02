//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Refuse_Restart_Worker_After_Deliberate_Stop: refuse a restart worker after a deliberate stop

#[tokio::test]
async fn Fn() {
	let Name = "supervisor-test-stopped-in-progress";

	let Inner = Entry(Name);

	{
		let mut State = Lock(&Inner.State);

		State.Phase = Phase::Backing_Off;

		State.Restart_Suppressed = true;

		State.Restart_In_Progress = true;
	}

	let Started =
		Start(ChildSpecification::New(Name, Echo_Command("never-spawned")))
			.await;

	assert!(matches!(Started, Err(Start_Error::Stopping { .. })));

	let Snapshot = Snapshot(Name).expect("refused name stays in the table");

	assert_eq!(Snapshot.Generation, 0);

	assert_eq!(Snapshot.Phase, Phase::Backing_Off);

	assert_eq!(Snapshot.PID, None);
}

use crate::Platform::Process::Supervisor::{
	Child_Specification::ChildSpecification,
	Supervisor_State::Phase,
	Runtime::{
		Query::Snapshot::Fn as Snapshot,
		Start::Fn as Start,
		Start_Error::Enum as Start_Error,
		State::{Entry::Fn as Entry, Lock::Fn as Lock},
	},
};
use super::Echo_Command::Fn as Echo_Command;
