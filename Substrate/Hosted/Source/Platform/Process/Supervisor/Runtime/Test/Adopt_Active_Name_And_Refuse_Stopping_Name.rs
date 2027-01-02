//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Adopt_Active_Name_And_Refuse_Stopping_Name: adopt an active name and refuse a stopping name

#[tokio::test]
async fn Fn() {
	#[cfg(windows)]
	let Command = crate::Process::Specification::New("cmd")
		.With_Arguments(["/C", "ping -n 30 127.0.0.1 > nul"]);

	#[cfg(not(windows))]
	let Command = crate::Process::Specification::New("sh")
		.With_Arguments(["-c", "sleep 30"]);

	let Handle =
		Start(ChildSpecification::New("supervisor-test-adopt", Command))
			.await
			.expect("long child spawns");

	let First_PID = Handle.PID().expect("pid recorded");

	let Adopted = Start(ChildSpecification::New(
		"supervisor-test-adopt",
		Echo_Command("ignored"),
	))
	.await
	.expect("active name is adopted");

	assert_eq!(Adopted.PID(), Some(First_PID));

	Handle.Stop().await;

	let Stopping = Entry("supervisor-test-stopping");

	Lock(&Stopping.State).Phase = Phase::Stopping;

	let Result = Start(ChildSpecification::New(
		"supervisor-test-stopping",
		Echo_Command("late"),
	))
	.await;

	assert!(matches!(Result, Err(Start_Error::Stopping { .. })));
}

use crate::Platform::Process::Supervisor::{ChildSpecification, Phase};
use crate::Platform::Process::Supervisor::Runtime::Start::Fn as Start;
use crate::Platform::Process::Supervisor::Runtime::Start_Error::Enum as Start_Error;
use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;

use super::Echo_Command::Fn as Echo_Command;
