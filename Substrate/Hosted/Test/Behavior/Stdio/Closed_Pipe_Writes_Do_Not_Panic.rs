//! # Hosted::Test::Behavior::Stdio::Closed_Pipe_Writes_Do_Not_Panic
//!
//! ## Contract
//!
//! - `Hosted::Stdio::{Stdout, Stderr, Flush, Warn}` and the
//!   `BestEffort_Stdout!`/`BestEffort_Stderr!` macros MUST NOT panic when the
//!   inherited standard streams are closed pipes; every call returns normally.
//!
//! ## Limits
//!
//! - Runs this test binary in a child process with piped stdout/stderr whose
//!   read ends the parent drops before the child writes. The child writes a
//!   marker file after every call returns, so a panic or an early abort is
//!   observed as a missing marker or a non-zero exit status.

const MARKER:&str = "LAND_TESTSUPPORT_STDIO_CLOSED_PIPE";

#[test]
fn Fn() {

	if std::env::var_os(MARKER).is_some() {
		let Path = std::env::var_os("LAND_TESTSUPPORT_STDIO_MARKER")
			.expect("marker path");

		// Give the parent time to drop both read ends of the pipes.
		std::thread::sleep(std::time::Duration::from_millis(150));

		let _ = Hosted::Stdio::Stdout::Fn(format_args!("closed stdout\n"));

		let _ = Hosted::Stdio::Stderr::Fn(format_args!("closed stderr\n"));

		let _ = Hosted::Stdio::Flush::Fn();

		let _ = Hosted::Stdio::Warn::Fn(format_args!("closed warning"));

		Hosted::BestEffort_Stdout!("closed stdout macro {}\n", 1);

		Hosted::BestEffort_Stderr!("closed stderr macro {}\n", 2);

		std::fs::write(&Path, b"ok").expect("marker written");

		// Exit before libtest prints its summary to the closed streams.
		std::process::exit(0);
	}

	let Marker =
		TestSupport::Scratch::File::Fn("hosted-stdio-closed-pipe", "", "ok");

	let Exe = std::env::current_exe().expect("current test binary");

	let mut Child = std::process::Command::new(Exe)
		.arg("Closed_Pipe_Writes_Do_Not_Panic")
		.arg("--nocapture")
		.env(MARKER, "1")
		.env("LAND_TESTSUPPORT_STDIO_MARKER", &Marker)
		.stdout(std::process::Stdio::piped())
		.stderr(std::process::Stdio::piped())
		.spawn()
		.expect("spawn child test binary");

	drop(Child.stdout.take());

	drop(Child.stderr.take());

	let Status = Child.wait().expect("wait for child test binary");

	let Wrote = std::fs::read(&Marker).is_ok();

	TestSupport::Scratch::Clean::Fn(&Marker);

	assert!(
		Status.success(),

		"closed-pipe child exited with {Status:?}; marker written: {Wrote}"
	);

	assert!(
		Wrote,

		"the child did not reach the end of its Stdio calls (a call panicked or aborted)"
	);
}
