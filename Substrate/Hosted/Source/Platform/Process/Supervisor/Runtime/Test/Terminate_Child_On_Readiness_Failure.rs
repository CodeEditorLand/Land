//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Terminate_Child_On_Readiness_Failure: terminate the child on readiness failure

#[tokio::test]
async fn Fn() {
	#[cfg(windows)]
	let Command = crate::Process::Specification::Specification::New("cmd")
		.With_Arguments(["/C", "ping -n 30 127.0.0.1 > nul"]);

	#[cfg(not(windows))]
	let Command = crate::Process::Specification::Specification::New("sh")
		.With_Arguments(["-c", "sleep 30"]);

	let Specification =
		ChildSpecification::New("supervisor-test-readiness", Command)
			.With_Readiness(Readiness_Probe::TCP {
				Host: String::from("127.0.0.1"),

				Port: 1,

				Interval: Duration::from_millis(10),

				Timeout: Duration::from_millis(150),

				Request_Timeout: Duration::from_millis(50),
			});

	let Handle = Start(Specification).await.expect("probe child spawns");

	let Failure =
		Handle.Wait_Ready().await.expect_err("closed port never becomes ready");

	assert_eq!(Failure.Timeout, Duration::from_millis(150));

	Handle.Wait_Stopped().await;

	let Snapshot = Handle.Snapshot();

	assert_eq!(Snapshot.Phase, Phase::Failed);

	assert_eq!(Snapshot.PID, None);

	assert_eq!(Snapshot.Readiness, Readiness_State::Failed);
}

use std::time::Duration;

use crate::Platform::Process::Supervisor::{
	Child_Specification::ChildSpecification,
	Supervisor_State::Phase,
	Readiness_Probe::Readiness_Probe,
	Supervisor_State::Readiness_State,
	Runtime::Start::Fn as Start,
};
