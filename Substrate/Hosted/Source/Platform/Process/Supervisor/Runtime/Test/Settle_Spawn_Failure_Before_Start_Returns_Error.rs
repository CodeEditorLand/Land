//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Settle_Spawn_Failure_Before_Start_Returns_Error: settle a spawn failure before Start returns the error

#[tokio::test]
async fn Fn() {
	let Specification = ChildSpecification::New(
		"supervisor-test-spawn-failure",
		crate::Process::Specification::New(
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

use crate::Platform::Process::Supervisor::{ChildSpecification, Phase};
use crate::Platform::Process::Supervisor::Runtime::Query::Is_Running::Fn as Is_Running;
use crate::Platform::Process::Supervisor::Runtime::Query::Snapshot::Fn as Snapshot;
use crate::Platform::Process::Supervisor::Runtime::Start::Fn as Start;
use crate::Platform::Process::Supervisor::Runtime::Start_Error::Enum as Start_Error;
