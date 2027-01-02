//! # Hosted::Platform::Process::Test::Verify_Windows_Listener_Identity_Before_Terminating: verify Windows listener identity before terminating

#[cfg(windows)]
#[test]
fn Fn() {
	// Bind an ephemeral loopback listener in this process to learn a free
	// port, then release it and let a child powershell listen on it.
	let Probe = std::net::TcpListener::bind(("127.0.0.1", 0))
		.expect("bind probe listener");

	let Port = Probe.local_addr().expect("probe address").port();

	drop(Probe);

	let Marker = "stale-sweep-marker";

	let Script = format!(
		"$l = [System.Net.Sockets.TcpListener]::new(\
		 [System.Net.IPAddress]::Loopback, {Port}); $l.Start(); \
		 Start-Sleep -Seconds 60 # {Marker}"
	);

	let mut Child = Windows_Script_Command(&Script);

	let PID = Child.id();

	// Wait for the child listener to appear in the owner table.
	let Deadline = std::time::Instant::now() + Duration::from_secs(10);

	loop {
		if Listener_PIDs(Port).contains(&PID) {
			break;
		}

		assert!(
			std::time::Instant::now() < Deadline,
			"child listener on port {Port} did not appear; saw {:?}",
			Listener_PIDs(Port)
		);

		std::thread::sleep(Duration::from_millis(100));
	}

	// A foreign expected image must leave the listener alone.
	let Foreign = Expected {
		Image: String::from("node.exe"),

		Command_Line_Fragments: vec![String::from(Marker)],

		Created_Before: u64::MAX,
	};

	let Refused = Sweep_Listener(Port, &Foreign, Duration::from_millis(50));

	let Refused_Candidate = Refused
		.Candidates
		.iter()
		.find(|Candidate| Candidate.PID == PID)
		.expect("listener candidate reported");

	assert_eq!(Refused_Candidate.Verdict, Verdict::Foreign_Image);

	assert!(!Refused_Candidate.Terminated);

	assert!(Is_Alive(PID), "foreign-image listener must stay alive");

	// A foreign command line must leave it alone too.
	let Wrong_Command = Expected {
		Image: String::from("powershell.exe"),

		Command_Line_Fragments: vec![String::from("some-other-script.js")],

		Created_Before: u64::MAX,
	};

	let Refused =
		Sweep_Listener(Port, &Wrong_Command, Duration::from_millis(50));

	let Refused_Candidate = Refused
		.Candidates
		.iter()
		.find(|Candidate| Candidate.PID == PID)
		.expect("listener candidate reported");

	assert_eq!(Refused_Candidate.Verdict, Verdict::Foreign_Command_Line);

	assert!(Is_Alive(PID), "foreign-command-line listener must stay alive");

	// A creation bound older than the child refuses it as newer.
	let Too_Old = Expected {
		Image: String::from("powershell.exe"),

		Command_Line_Fragments: vec![String::from(Marker)],

		Created_Before: 1,
	};

	let Refused = Sweep_Listener(Port, &Too_Old, Duration::from_millis(50));

	let Refused_Candidate = Refused
		.Candidates
		.iter()
		.find(|Candidate| Candidate.PID == PID)
		.expect("listener candidate reported");

	assert_eq!(Refused_Candidate.Verdict, Verdict::Newer_Than_Bound);

	assert!(Is_Alive(PID), "newer listener must stay alive");

	// The full verified identity terminates the stale listener tree.
	let Verified = Expected {
		Image: String::from("powershell.exe"),

		Command_Line_Fragments: vec![String::from(Marker)],

		Created_Before: u64::MAX,
	};

	let Swept = Sweep_Listener(Port, &Verified, Duration::from_millis(100));

	let Swept_Candidate = Swept
		.Candidates
		.iter()
		.find(|Candidate| Candidate.PID == PID)
		.expect("listener candidate reported");

	assert_eq!(Swept_Candidate.Verdict, Verdict::Stale);

	assert!(Swept_Candidate.Terminated);

	assert!(Wait_Dead(PID), "verified stale listener {PID} survived sweep");

	let _ = Child.wait();
}

use std::time::Duration;

use crate::Platform::Process::Native::Is_Alive::Fn as Is_Alive;
use crate::Platform::Process::Sweep::Listener_PIDs::Fn as Listener_PIDs;
use crate::Platform::Process::Sweep::Sweep_Listener::Fn as Sweep_Listener;
use crate::Platform::Process::Verify::Expected::Struct as Expected;
use crate::Platform::Process::Verify::Verdict::Enum as Verdict;

#[cfg(windows)]
use super::{
	Wait_Dead::Fn as Wait_Dead,
	Windows_Script_Command::Fn as Windows_Script_Command,
};
