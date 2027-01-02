//! # Hosted::Test::Behavior::Stdio::Closed_Pipe_Writes_Do_Not_Panic: `Hosted::Stdio::{Stdout, Stderr, Flush, Warn}` and the `BestEffort_Stdout!`/`BestEffort_Stderr!` macros MUST NOT panic when the inherited standard streams are
//!
//! ## Contract
//!
//! - `Hosted::Stdio::{Stdout, Stderr, Flush, Warn}` and the
//!   `BestEffort_Stdout!`/`BestEffort_Stderr!` macros MUST NOT panic when the
//!   inherited standard streams are closed pipes; every call returns normally.
//!
//! ## Limits
//!
//! - Runs this test binary in a child process with piped stdout/stderr. The
//!   child runs with `--quiet` so libtest writes only its synchronous startup
//!   line before the body; the child signals readiness from its body, the
//!   parent drops both read ends and releases it, and only then does the child
//!   call `Hosted::Stdio`. The child writes a marker file after every call
//!   returns, so a panic or an early abort is observed as a missing marker or a
//!   non-zero exit status.

const MARKER: &str = "LAND_TESTSUPPORT_STDIO_CLOSED_PIPE";

const READY: &[u8] = b"ready";

const RELEASE: &[u8] = b"release";

const WAIT: std::time::Duration = std::time::Duration::from_secs(10);

const POLL: std::time::Duration = std::time::Duration::from_millis(5);

#[test]
fn Fn() {
	if std::env::var_os(MARKER).is_some() {
		let Marker = std::path::PathBuf::from(
			std::env::var_os("LAND_TESTSUPPORT_STDIO_MARKER")
				.expect("marker path"),
		);

		let Ready = Marker.with_extension("ready");

		let Release = Marker.with_extension("release");

		std::fs::write(&Ready, READY).expect("ready file written");

		let Deadline = std::time::Instant::now() + WAIT;

		while !std::fs::read(&Release)
			.map(|Bytes| Bytes.as_slice() == RELEASE)
			.unwrap_or(false)
		{
			assert!(
				std::time::Instant::now() < Deadline,
				"the parent did not close the pipes and release the child"
			);

			std::thread::sleep(POLL);
		}

		let _ = Hosted::Stdio::Stdout::Fn(format_args!("closed stdout\n"));

		let _ = Hosted::Stdio::Stderr::Fn(format_args!("closed stderr\n"));

		let _ = Hosted::Stdio::Flush::Fn();

		let _ = Hosted::Stdio::Warn::Fn(format_args!("closed warning"));

		Hosted::BestEffort_Stdout!("closed stdout macro {}\n", 1);

		Hosted::BestEffort_Stderr!("closed stderr macro {}\n", 2);

		std::fs::write(&Marker, b"ok").expect("marker written");

		// Exit before libtest prints its summary to the closed streams.
		std::process::exit(0);
	}

	let Marker =
		TestSupport::Scratch::File::Fn("hosted-stdio-closed-pipe", "", "ok");

	let Ready =
		TestSupport::Scratch::File::Fn("hosted-stdio-closed-pipe", "", "ready");

	let Release = TestSupport::Scratch::File::Fn(
		"hosted-stdio-closed-pipe",
		"",
		"release",
	);

	let Exe = std::env::current_exe().expect("current test binary");

	let mut Child = std::process::Command::new(Exe)
		.arg("Closed_Pipe_Writes_Do_Not_Panic")
		.arg("--quiet")
		.arg("--nocapture")
		.env(MARKER, "1")
		.env("LAND_TESTSUPPORT_STDIO_MARKER", &Marker)
		.stdout(std::process::Stdio::piped())
		.stderr(std::process::Stdio::piped())
		.spawn()
		.expect("spawn child test binary");

	let Deadline = std::time::Instant::now() + WAIT;

	while !std::fs::read(&Ready)
		.map(|Bytes| Bytes.as_slice() == READY)
		.unwrap_or(false)
	{
		if let Some(Status) = Child.try_wait().expect("poll child test binary")
		{
			panic!("closed-pipe child exited before it was ready: {Status:?}");
		}

		if std::time::Instant::now() >= Deadline {
			let _ = Child.kill();

			let _ = Child.wait();

			panic!("closed-pipe child did not reach its body");
		}

		std::thread::sleep(POLL);
	}

	drop(Child.stdout.take());

	drop(Child.stderr.take());

	std::fs::write(&Release, RELEASE).expect("release file written");

	let Status = Child.wait().expect("wait for child test binary");

	let Wrote = std::fs::read(&Marker).is_ok();

	TestSupport::Scratch::Clean::Fn(&Marker);

	TestSupport::Scratch::Clean::Fn(&Ready);

	TestSupport::Scratch::Clean::Fn(&Release);

	assert!(
		Status.success(),
		"closed-pipe child exited with {Status:?}; marker written: {Wrote}"
	);

	assert!(
		Wrote,
		"the child did not reach the end of its Stdio calls (a call panicked or aborted)"
	);
}
