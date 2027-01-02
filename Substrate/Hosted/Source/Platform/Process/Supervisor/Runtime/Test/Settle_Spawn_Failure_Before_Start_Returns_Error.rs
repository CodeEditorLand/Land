//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Settle_Spawn_Failure_Before_Start_Returns_Error: settle a spawn failure before Start returns the error

#[tokio::test]
async fn Fn() {
	let Specification = ChildSpecification::New(
		"supervisor-test-spawn-failure",
		crate::Process::Specification::Specification::New(
			"definitely-not-a-real-supervisor-test-program",
		),
	);

	let Started = Start(Specification).await;

	assert!(matches!(Started, Err(Start_Error::Spawn { .. })));

	let Snapshot = Snapshot("supervisor-test-spawn-failure")
		.expect("failed name stays in the table");

	assert_eq!(Snapshot.Phase, Phase::Failed);

	assert_eq!(Snapshot.PID, None);

	assert!(Snapshot.Last_Error.is_some());

	assert!(!Is_Running("supervisor-test-spawn-failure"));
}

use crate::Platform::Process::Supervisor::{
	Child_Specification::ChildSpecification,
	Supervisor_State::Phase,
	Runtime::{
		Query::{Is_Running::Fn as Is_Running, Snapshot::Fn as Snapshot},
		Start::Fn as Start,
		Start_Error::Enum as Start_Error,
	},
};
