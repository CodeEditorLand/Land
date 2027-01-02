//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Stop_Terminates_Long_Running_Child: stop terminates a long-running child

#[tokio::test]
async fn Fn() {
	#[cfg(windows)]
	let Command = crate::Process::Specification::New("cmd")
		.With_Arguments(["/C", "ping -n 30 127.0.0.1 > nul"]);

	#[cfg(not(windows))]
	let Command = crate::Process::Specification::New("sh")
		.With_Arguments(["-c", "sleep 30"]);

	let Specification =
		ChildSpecification::New("supervisor-test-stop", Command);

	let Handle = Start(Specification).await.expect("long child spawns");

	assert!(Is_Running("supervisor-test-stop"));

	let PID = Handle.PID().expect("pid recorded");

	Handle.Stop().await;

	let Snapshot = Handle.Snapshot();

	assert_eq!(Snapshot.Phase, Phase::Stopped);

	assert_eq!(Snapshot.PID, None);

	assert!(!crate::Platform::Process::Native::Is_Alive::Fn(PID));
}

use crate::Platform::Process::Supervisor::{ChildSpecification, Phase};
use crate::Platform::Process::Supervisor::Runtime::Query::Is_Running::Fn as Is_Running;
use crate::Platform::Process::Supervisor::Runtime::Start::Fn as Start;
