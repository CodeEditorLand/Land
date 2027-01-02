//! # Hosted::Test::Process: process runner gates
//!
//! ## Contract
//!
//! - `Run::Await` MUST capture bounded stdout/stderr, report the real exit code
//!   and mark only a zero-code natural exit as `Success`.
//! - `Run::Await` MUST apply the extra environment and working directory.
//! - `Run::Await` MUST forward chunks to a bounded channel without losing
//!   bytes, keep draining when the receiver is dropped, and leave the outcome
//!   capture empty for a streamed stream.
//! - `Run::Await` MUST time out at the one total deadline, cancel on the token,
//!   and in both cases kill the whole process tree (a grandchild included),
//!   reap the direct child and report `TimedOut`/`Cancelled`.
//! - Dropping the run future MUST kill the whole tree; `Run::Block` MUST work
//!   from synchronous code and from inside another runtime.
//! - A missing program MUST be `Error::Spawn`; a pre-cancelled token MUST win
//!   over a child that exits immediately and MUST NOT be `Success`.
//! - `Stdin::Bytes` MUST deliver the payload concurrently with output capture,
//!   close the pipe at end-of-input, record no `InputError` on a normal read,
//!   and surface a broken-pipe write failure as `InputError` without turning
//!   the run into an `Error`.
//! - `Capture::Push` MUST bound kept bytes, count every byte and report
//!   truncation.
//! - `Spawn::Live` and `Spawn::Detached` MUST report a missing program as
//!   `Error::Spawn` synchronously; `Creation_Flags` MUST apply
//!   `CREATE_NO_WINDOW` on Windows only.
//! - `Spawn::Live` MUST expose a duplex stdin/stdout round-trip through the
//!   async pipe handles, MUST bound captured output for untaken pipes in
//!   `Child::Wait`, MUST kill the whole tree on cancellation, timeout and drop
//!   of an owned child, and MUST leave a detached child running after drop.
//! - `Specification` sandbox policy MUST default to `Process_Group` true and no
//!   `Memory_Limit_Bytes`, `Parent_Death_Signal` or `Sandbox_Profile`;
//!   `Spawn::Live` MUST reject a non-`None` `Sandbox_Profile` on non-macOS as
//!   `Error::Spawn`, and on Unix the command builder MUST apply
//!   `Process_Group`, `Memory_Limit_Bytes` (`RLIMIT_AS`) and
//!   `Parent_Death_Signal` (`PR_SET_PDEATHSIG` on Linux/Android) in the child
//!   before exec.
//!
//! ## Limits
//!
//! - Uses the host shell (`cmd /C` on Windows, `sh -c` on Unix) and
//!   `powershell` for the Windows sleeping tree; tests are native-only and
//!   spawn real short-lived processes.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::time::{Duration, Instant};

use Hosted::{
	Platform::Process::Ownership::Policy::Enum as Policy,
	Time::Scope::Scope as Cancellation,
	Process::{
		Capture::Capture,
		Error::Error,
		Output::Output,
		Run,
		Spawn,
		Specification::Specification,
		Status::Status,
		Stdin::Stdin,
	},
};
use tokio::sync::mpsc;

/// A shell command specification for `Script`.
fn Shell_Specification(Script: &str) -> Specification {
	#[cfg(windows)]
	{
		Specification::New("cmd").With_Arguments(["/C", Script])
	}

	#[cfg(unix)]
	{
		Specification::New("sh").With_Arguments(["-c", Script])
	}
}

/// A shell script that prints its sleeping grandchild's PID then waits.
fn Tree_Script() -> &'static str {
	#[cfg(windows)]
	{
		"$p = Start-Process -FilePath powershell -ArgumentList '-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 60' -PassThru -WindowStyle Hidden; [Console]::Out.WriteLine($p.Id); [Console]::Out.Flush(); Start-Sleep -Seconds 60"
	}

	#[cfg(unix)]
	{
		"sleep 60 & echo $!; wait"
	}
}

/// A specification that runs `Tree_Script` with the requested stdout mode.
fn Tree_Specification(Stdout: Output) -> Specification {
	#[cfg(windows)]
	{
		Specification::New("powershell")
			.With_Arguments([
				"-NoProfile",
				"-NonInteractive",
				"-Command",
				Tree_Script(),
			])
			.With_Stdout(Stdout)
	}

	#[cfg(unix)]
	{
		Specification::New("sh")
			.With_Arguments(["-c", Tree_Script()])
			.With_Stdout(Stdout)
	}
}

/// Reads streamed chunks until the first complete line parses as a PID.
async fn Read_PID(
	Receiver: &mut mpsc::Receiver<Vec<u8>>,

	Buffer: &mut String,
) -> u32 {
	loop {
		let Chunk =
			tokio::time::timeout(Duration::from_secs(15), Receiver.recv())
				.await
				.expect("tree child printed a PID line in time")
				.expect("stream stayed open until the PID line");

		Buffer.push_str(&String::from_utf8_lossy(&Chunk));

		if let Some(End) = Buffer.find('\n') {
			if let Ok(PID) = Buffer[..End].trim().parse::<u32>() {
				return PID;
			}
		}
	}
}

/// Reads streamed bytes from an async pipe until the first line parses as a
/// PID.
async fn Read_PID_From_Stream<R>(Reader: &mut R, Buffer: &mut String) -> u32
where
	R: tokio::io::AsyncRead + Unpin, {
	use tokio::io::AsyncReadExt;

	let mut Chunk = [0u8; 1024];

	loop {
		let Read = tokio::time::timeout(
			Duration::from_secs(15),
			Reader.read(&mut Chunk),
		)
		.await
		.expect("tree child printed a PID line in time")
		.expect("stdout stayed readable until the PID line");

		assert!(Read > 0, "stdout closed before the PID line");

		Buffer.push_str(&String::from_utf8_lossy(&Chunk[..Read]));

		if let Some(End) = Buffer.find('\n') {
			if let Ok(PID) = Buffer[..End].trim().parse::<u32>() {
				return PID;
			}
		}
	}
}

/// A specification for a child that echoes one stdin line to stdout.
fn Duplex_Specification() -> Specification {
	#[cfg(windows)]
	let mut Spec = Specification::New("powershell").With_Arguments([
		"-NoProfile",

		"-NonInteractive",

		"-Command",

		"$line=[Console]::In.ReadLine(); [Console]::Out.WriteLine($line); [Console]::Out.Flush()",
	]);

	#[cfg(unix)]
	let mut Spec = Specification::New("cat");

	Spec.Stdin = Stdin::Piped;

	Spec.Stdout = Output::Capture;

	Spec.Stderr = Output::Null;

	Spec
}

/// Whether `PID` still names a live process.
fn Process_Alive(PID: u32) -> bool {
	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;

		let Output = std::process::Command::new("tasklist")
			.args(["/FI", &format!("PID eq {PID}"), "/NH", "/FO", "CSV"])
			.creation_flags(0x0800_0000)
			.output();

		match Output {
			Ok(Output) => {
				String::from_utf8_lossy(&Output.stdout).lines().any(|Line| {
					Line.split(',')
						.nth(1)
						.map(|Field| Field.trim_matches('"') == PID.to_string())
						.unwrap_or(false)
				})
			},

			Err(_) => false,
		}
	}

	#[cfg(unix)]
	{
		// SAFETY: signal 0 only probes existence of a plain integer PID.
		unsafe { libc::kill(PID as i32, 0) == 0 }
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = PID;

		false
	}
}

/// Polls until `PID` is gone or three seconds pass.
fn Wait_Dead(PID: u32) -> bool {
	let Deadline = Instant::now() + Duration::from_secs(3);

	loop {
		if !Process_Alive(PID) {
			return true;
		}

		if Instant::now() >= Deadline {
			return false;
		}

		std::thread::sleep(Duration::from_millis(20));
	}
}

/// A unique temporary directory for the working-directory test.
fn Scratch_Directory() -> std::path::PathBuf {
	static NEXT: std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	let Unique = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	TestSupport::Scratch::Dir::Fn(
		"hosted-process-test",
		&format!("workdir-{Unique}"),
	)
}

/// A specification that echoes `Bytes` from stdin to stdout and exits.
fn Stdin_Echo_Specification(Bytes: Vec<u8>) -> Specification {
	#[cfg(windows)]
	let mut Specification = Specification::New("powershell").With_Arguments([
		"-NoProfile",
		"-NonInteractive",
		"-Command",
		"$t=[Console]::In.ReadToEnd(); [Console]::Out.Write($t)",
	]);

	#[cfg(unix)]
	let mut Specification = Specification::New("cat");

	Specification.Stdin = Stdin::Bytes(Bytes);

	Specification
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Captures_Stdout_And_Exit_Code() {
	let Spec = Shell_Specification("echo hello");

	let Outcome =
		Run::Await(&Spec, &Cancellation::New()).await.expect("echo runs");

	assert_eq!(Outcome.Status, Status::Exited);

	assert_eq!(Outcome.ExitCode, Some(0));

	assert!(Outcome.Success);

	assert!(Outcome.Is_Success());

	assert_eq!(Outcome.Stdout.Text().trim(), "hello");

	assert!(!Outcome.Stdout.Truncated);

	assert_eq!(Outcome.Stdout.Total, Outcome.Stdout.Bytes.len() as u64);

	assert!(Outcome.Stderr.Is_Empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Reports_Nonzero_Exit_As_Structured_Outcome() {
	let Spec = Shell_Specification("exit 7");

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("exit is a structured outcome");

	assert_eq!(Outcome.Status, Status::Exited);

	assert_eq!(Outcome.ExitCode, Some(7));

	assert!(!Outcome.Success);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Captures_Stderr_Separately() {
	let Spec = Shell_Specification("echo oops 1>&2");

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("stderr command runs");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stderr.Text().trim(), "oops");

	assert!(Outcome.Stdout.Is_Empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Applies_Environment_And_WorkingDirectory() {
	let Directory = Scratch_Directory();

	#[cfg(windows)]
	let Script = "echo %LAND_HOSTED_PROCESS_TEST% & cd";

	#[cfg(unix)]
	let Script = "printf '%s\\n' \"$LAND_HOSTED_PROCESS_TEST\"; pwd";

	let Spec = Shell_Specification(Script)
		.With_WorkingDirectory(&Directory)
		.With_Environment([("LAND_HOSTED_PROCESS_TEST", "hosted-value")]);

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("environment command runs");

	assert!(Outcome.Success);

	let Lines: Vec<String> = Outcome
		.Stdout
		.Text()
		.lines()
		.map(|Line| Line.trim().to_string())
		.filter(|Line| !Line.is_empty())
		.collect();

	assert_eq!(Lines.first().map(String::as_str), Some("hosted-value"));

	assert_eq!(
		Lines.get(1).map(String::as_str),
		Some(Directory.display().to_string().as_str())
	);

	let _ = std::fs::remove_dir_all(&Directory);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Bounds_Captured_Output_And_Keeps_Draining() {
	#[cfg(windows)]
	let Script = "for /L %i in (1,1,200) do @echo 0123456789";

	#[cfg(unix)]
	let Script =
		"i=0; while [ $i -lt 200 ]; do echo 0123456789; i=$((i+1)); done";

	let Spec = Shell_Specification(Script).With_OutputLimit(64);

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("chatty command runs");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Bytes.len(), 64);

	assert!(Outcome.Stdout.Truncated);

	assert!(Outcome.Stdout.Total > 2000);

	assert_eq!(Outcome.Stdout.Text().len(), 64);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Streams_Chunks_To_Bounded_Channel() {
	let (Sender, mut Receiver) = mpsc::channel::<Vec<u8>>(2);

	let Spec = Shell_Specification("echo alpha & echo beta")
		.With_Stdout(Output::Stream(Sender));

	let Collector = tokio::spawn(async move {
		let mut All = Vec::new();

		while let Some(Chunk) = Receiver.recv().await {
			All.extend_from_slice(&Chunk);
		}

		All
	});

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("streamed command runs");

	let All = Collector.await.expect("collector joins");

	assert!(Outcome.Success);

	let Lines: Vec<&str> = String::from_utf8_lossy(&All)
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| if Line == "alpha" { "alpha" } else { "beta" })
		.collect();

	assert_eq!(Lines, vec!["alpha", "beta"]);

	assert!(Outcome.Stdout.Bytes.is_empty());

	assert_eq!(Outcome.Stdout.Total, All.len() as u64);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Dropped_Stream_Receiver_Still_Drains() {
	let (Sender, Receiver) = mpsc::channel::<Vec<u8>>(1);

	drop(Receiver);

	#[cfg(windows)]
	let Script = "for /L %i in (1,1,200) do @echo 0123456789";

	#[cfg(unix)]
	let Script =
		"i=0; while [ $i -lt 200 ]; do echo 0123456789; i=$((i+1)); done";

	let Spec = Shell_Specification(Script)
		.With_Stdout(Output::Stream(Sender))
		.With_Timeout(Duration::from_secs(15));

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("dropped receiver must not hang the child");

	assert!(Outcome.Success);

	assert!(Outcome.Stdout.Bytes.is_empty());

	assert!(Outcome.Stdout.Total > 2000);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Times_Out_And_Kills_Grandchild() {
	let (Sender, mut Receiver) = mpsc::channel::<Vec<u8>>(8);

	let Spec = Tree_Specification(Output::Stream(Sender))
		.With_Timeout(Duration::from_millis(3000));

	let Started = Instant::now();

	let Cancel = Cancellation::New();

	let (Outcome, PID) = tokio::join!(Run::Await(&Spec, &Cancel), async {
		let mut Buffer = String::new();

		Read_PID(&mut Receiver, &mut Buffer).await
	});

	let Outcome = Outcome.expect("timeout is a structured outcome");

	assert_eq!(Outcome.Status, Status::TimedOut);

	assert!(!Outcome.Success);

	assert!(Started.elapsed() < Duration::from_secs(15));

	assert!(Outcome.Stdout.Bytes.is_empty());

	assert!(Wait_Dead(PID), "grandchild {PID} survived the total timeout");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Cancels_Running_Tree_And_Kills_Grandchild() {
	let Cancel = Cancellation::New();

	let Trigger = Cancel.clone();

	let (Sender, mut Receiver) = mpsc::channel::<Vec<u8>>(8);

	let Spec = Tree_Specification(Output::Stream(Sender));

	let (Outcome, PID) = tokio::join!(Run::Await(&Spec, &Cancel), async move {
		let mut Buffer = String::new();

		let PID = Read_PID(&mut Receiver, &mut Buffer).await;

		assert!(Trigger.Cancel(), "first cancel transitions the token");

		assert!(!Trigger.Cancel(), "second cancel is idempotent");

		assert!(Trigger.Is_Cancelled());

		PID
	});

	let Outcome = Outcome.expect("cancellation is a structured outcome");

	assert_eq!(Outcome.Status, Status::Cancelled);

	assert!(!Outcome.Success);

	assert!(Wait_Dead(PID), "grandchild {PID} survived cancellation");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Dropping_Run_Future_Kills_Grandchild() {
	let (Sender, mut Receiver) = mpsc::channel::<Vec<u8>>(8);

	let Spec = Tree_Specification(Output::Stream(Sender));

	let Cancel = Cancellation::New();

	let PID = {
		let Run_Future = Run::Await(&Spec, &Cancel);

		tokio::pin!(Run_Future);

		let mut Buffer = String::new();

		tokio::select! {
			PID = Read_PID(&mut Receiver, &mut Buffer) => PID,

			Result = &mut Run_Future => {
				panic!("tree child exited before it could be dropped: {Result:?}")
			},
		}
	};

	assert!(
		Wait_Dead(PID),
		"grandchild {PID} survived dropping the run future"
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Pre_Cancelled_Token_Wins_And_Is_Not_Success() {
	let Cancel = Cancellation::New();

	assert!(Cancel.Cancel());

	let Outcome = Run::Await(&Shell_Specification("echo raced"), &Cancel)
		.await
		.expect("pre-cancelled run still settles");

	assert_eq!(Outcome.Status, Status::Cancelled);

	assert!(!Outcome.Success);

	assert!(Outcome.Is_Success() == false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Zero_Timeout_Settles_TimedOut() {
	let Spec = Tree_Specification(Output::Discard).With_Timeout(Duration::ZERO);

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("zero timeout settles");

	assert_eq!(Outcome.Status, Status::TimedOut);

	assert!(!Outcome.Success);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Spawn_Failure_Is_An_Error() {
	let Spec = Specification::New("land-hosted-process-missing-executable-xyz");

	let Failure = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect_err("missing executable cannot spawn");

	match Failure {
		Error::Spawn { Program, Message } => {
			assert!(
				Program.contains("land-hosted-process-missing-executable-xyz")
			);

			assert!(!Message.is_empty());
		},

		Other => panic!("expected Error::Spawn, got {Other:?}"),
	}
}

#[test]
fn Block_Runs_From_Synchronous_Code() {
	let Outcome =
		Run::Block(&Shell_Specification("echo blocked"), &Cancellation::New())
			.expect("blocking run succeeds");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Text().trim(), "blocked");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Block_Is_Safe_Inside_A_Runtime() {
	let Outcome =
		Run::Block(&Shell_Specification("echo nested"), &Cancellation::New())
			.expect("blocking run inside a runtime succeeds");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Text().trim(), "nested");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Writes_Stdin_Bytes_And_Closes_Pipe() {
	let Spec = Stdin_Echo_Specification(b"hello stdin".to_vec());

	let Outcome =
		Run::Await(&Spec, &Cancellation::New()).await.expect("stdin echo runs");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Text(), "hello stdin");

	assert_eq!(Outcome.InputError, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Writes_Large_Stdin_Concurrently_With_Capture() {
	let Payload = vec![b'x'; 128 * 1024];

	let Spec = Stdin_Echo_Specification(Payload.clone())
		.With_Timeout(Duration::from_secs(20));

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("large stdin echo runs");

	assert!(Outcome.Success);

	assert_eq!(Outcome.InputError, None);

	assert_eq!(Outcome.Stdout.Bytes, Payload);

	assert!(!Outcome.Stdout.Truncated);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Reports_Stdin_Write_Error_Without_Failing_Run() {
	let mut Spec = Shell_Specification("exit 0");

	Spec.Stdin = Stdin::Bytes(vec![b'y'; 1024 * 1024]);

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("a child that exits without reading stdin still settles");

	assert!(Outcome.Success);

	assert!(
		Outcome.InputError.is_some(),
		"a child that never reads stdin should surface a broken-pipe write error"
	);
}

#[test]
fn Capture_Bounds_Bytes_And_Reports_Truncation() {
	let mut Capture = Capture::New();

	Capture.Push(b"abc", 4);

	assert_eq!(Capture.Bytes, b"abc");

	assert_eq!(Capture.Total, 3);

	assert!(!Capture.Truncated);

	Capture.Push(b"def", 4);

	assert_eq!(Capture.Bytes, b"abcd");

	assert_eq!(Capture.Total, 6);

	assert!(Capture.Truncated);

	Capture.Push(b"", 4);

	assert_eq!(Capture.Total, 6);

	let mut Empty = Capture::New();

	Empty.Push(b"x", 0);

	assert!(Empty.Bytes.is_empty());

	assert_eq!(Empty.Total, 1);

	assert!(Empty.Truncated);

	let mut Counted = Capture::New();

	Counted.Count(b"abc");

	assert!(Counted.Bytes.is_empty());

	assert_eq!(Counted.Total, 3);

	assert!(!Counted.Truncated);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Await_Observed_Reports_The_Spawned_PID_Once_Before_Settlement() {
	use std::sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	};

	let Observed = Arc::new(AtomicU32::new(0));

	let Calls = Arc::new(AtomicU32::new(0));

	let Observer_Observed = Arc::clone(&Observed);

	let Observer_Calls = Arc::clone(&Calls);

	let Observer_Calls_Closure = Arc::clone(&Observer_Calls);

	let Spec = Shell_Specification("echo observed");

	let Observer = move |PID: u32| {
		Observer_Observed.store(PID, Ordering::SeqCst);

		Observer_Calls_Closure.fetch_add(1, Ordering::SeqCst);
	};

	let Outcome = Run::Await_Observed(&Spec, &Cancellation::New(), &Observer)
		.await
		.expect("observed echo runs");

	assert_eq!(Observer_Calls.load(Ordering::SeqCst), 1);

	assert_ne!(Observed.load(Ordering::SeqCst), 0);

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Text().trim(), "observed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Piped_Stdin_Stays_Open_Without_Writing_Until_Cancelled() {
	#[cfg(windows)]
	let Script = "more > nul & echo done";

	#[cfg(unix)]
	let Script = "cat >/dev/null; echo done";

	let mut Spec = Shell_Specification(Script);

	Spec.Stdin = Stdin::Piped;

	Spec.KillGrace = Duration::from_millis(100);

	let Cancel = Cancellation::New();

	let Await_Run = Run::Await(&Spec, &Cancel);

	tokio::pin!(Await_Run);

	let Early =
		tokio::time::timeout(Duration::from_millis(300), &mut Await_Run).await;

	assert!(
		Early.is_err(),
		"a piped stdin must stay open without EOF until the run settles"
	);

	Cancel.Cancel();

	let Outcome = Await_Run.await.expect("cancelled piped run settles");

	assert_eq!(Outcome.Status, Status::Cancelled);

	assert_eq!(Outcome.InputError, None);
}

#[test]
fn Hidden_Console_Flag_Is_Windows_Only() {
	assert_eq!(Spawn::Creation_Flags(false), 0);

	#[cfg(windows)]
	assert_eq!(Spawn::Creation_Flags(true), 0x0800_0000);

	#[cfg(not(windows))]
	assert_eq!(Spawn::Creation_Flags(true), 0);
}

#[test]
fn Live_Spawn_Failure_Surfaces_Synchronously() {
	let Spec = Specification::New("land-hosted-process-missing-executable-xyz");

	let Failure = Spawn::Live(&Spec, Policy::Owned, None)
		.expect_err("missing executable cannot spawn live");

	match Failure {
		Error::Spawn { Program, Message } => {
			assert!(
				Program.contains("land-hosted-process-missing-executable-xyz")
			);

			assert!(!Message.is_empty());
		},

		Other => panic!("expected Error::Spawn, got {Other:?}"),
	}

	let Detached = Spawn::Detached(&Spec)
		.expect_err("missing executable cannot spawn detached");

	assert!(matches!(Detached, Error::Spawn { .. }));
}

#[test]
fn Detached_Spawn_Reports_Success_Synchronously() {
	let mut Spec = Shell_Specification("exit 0");

	Spec.Stdin = Stdin::Null;

	Spec.Stdout = Output::Null;

	Spec.Stderr = Output::Null;

	Spawn::Detached(&Spec).expect("detached shell spawns synchronously");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Live_Child_Duplex_Stdin_Stdout_Round_Trip() {
	use tokio::io::{AsyncReadExt, AsyncWriteExt};

	let Spec = Duplex_Specification();

	let mut Child = Spawn::Live(&Spec, Policy::Owned, None)
		.expect("duplex child spawns synchronously");

	assert_ne!(Child.PID(), 0);

	let mut Stdin = Child
		.Take_Stdin_Async()
		.expect("stdin pipe converts")
		.expect("stdin is piped");

	let mut Stdout = Child
		.Take_Stdout_Async()
		.expect("stdout pipe converts")
		.expect("stdout is piped");

	Stdin.write_all(b"hello duplex\n").await.expect("stdin frame writes");

	Stdin.shutdown().await.expect("stdin pipe closes");

	let mut Reply = Vec::new();

	tokio::time::timeout(
		Duration::from_secs(30),
		Stdout.read_to_end(&mut Reply),
	)
	.await
	.expect("duplex child replies in time")
	.expect("stdout reads to EOF");

	assert!(
		String::from_utf8_lossy(&Reply).contains("hello duplex"),
		"round-trip reply was {:?}",
		String::from_utf8_lossy(&Reply)
	);

	let Outcome = tokio::time::timeout(Duration::from_secs(30), Child.Wait())
		.await
		.expect("duplex child exits in time")
		.expect("duplex child wait succeeds");

	assert_eq!(Outcome.Status, Status::Exited);

	assert!(Outcome.Success);

	assert_eq!(Outcome.ExitCode, Some(0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Live_Cancellation_Kills_Tree_And_Reports_Cancelled() {
	let Cancel = Cancellation::New();

	let Spec = Tree_Specification(Output::Capture);

	let mut Child = Spawn::Live(&Spec, Policy::Owned, Some(&Cancel))
		.expect("tree child spawns live");

	let mut Stdout = Child
		.Take_Stdout_Async()
		.expect("stdout pipe converts")
		.expect("stdout is piped");

	let mut Buffer = String::new();

	let PID = Read_PID_From_Stream(&mut Stdout, &mut Buffer).await;

	assert!(Cancel.Cancel(), "first cancel transitions the token");

	let Outcome = tokio::time::timeout(Duration::from_secs(15), Child.Wait())
		.await
		.expect("live cancellation settles in time")
		.expect("live cancellation wait succeeds");

	assert_eq!(Outcome.Status, Status::Cancelled);

	assert!(!Outcome.Success);

	assert!(Wait_Dead(PID), "grandchild {PID} survived live cancellation");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Live_Drop_Kills_Tree() {
	let Spec = Tree_Specification(Output::Capture);

	let mut Child = Spawn::Live(&Spec, Policy::Owned, None)
		.expect("tree child spawns live");

	let mut Stdout = Child
		.Take_Stdout_Async()
		.expect("stdout pipe converts")
		.expect("stdout is piped");

	let mut Buffer = String::new();

	let PID = Read_PID_From_Stream(&mut Stdout, &mut Buffer).await;

	drop(Child);

	assert!(
		Wait_Dead(PID),
		"grandchild {PID} survived dropping the live child"
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Live_Timeout_Terminates_Tree_And_Reports_TimedOut() {
	let Spec = Tree_Specification(Output::Capture)
		.With_Timeout(Duration::from_millis(3000));

	let mut Child = Spawn::Live(&Spec, Policy::Owned, None)
		.expect("tree child spawns live");

	let mut Stdout = Child
		.Take_Stdout_Async()
		.expect("stdout pipe converts")
		.expect("stdout is piped");

	let mut Buffer = String::new();

	let PID = Read_PID_From_Stream(&mut Stdout, &mut Buffer).await;

	let Started = Instant::now();

	let Outcome = tokio::time::timeout(Duration::from_secs(15), Child.Wait())
		.await
		.expect("live timeout settles in time")
		.expect("live timeout wait succeeds");

	assert_eq!(Outcome.Status, Status::TimedOut);

	assert!(!Outcome.Success);

	assert!(Started.elapsed() < Duration::from_secs(15));

	assert!(Wait_Dead(PID), "grandchild {PID} survived live timeout");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Live_Wait_Bounds_Captured_Output_For_Untaken_Pipes() {
	#[cfg(windows)]
	let Script = "for /L %i in (1,1,200) do @echo 0123456789";

	#[cfg(unix)]
	let Script =
		"i=0; while [ $i -lt 200 ]; do echo 0123456789; i=$((i+1)); done";

	let Spec = Shell_Specification(Script).With_OutputLimit(64);

	let mut Child = Spawn::Live(&Spec, Policy::Owned, None)
		.expect("chatty child spawns live");

	let Outcome = tokio::time::timeout(Duration::from_secs(20), Child.Wait())
		.await
		.expect("chatty child exits in time")
		.expect("chatty child wait succeeds");

	assert!(Outcome.Success);

	assert_eq!(Outcome.Stdout.Bytes.len(), 64);

	assert!(Outcome.Stdout.Truncated);

	assert!(Outcome.Stdout.Total > 2000);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Detached_Live_Drop_Leaves_Child_Running() {
	#[cfg(windows)]
	let Spec = Specification::New("cmd")
		.With_Arguments(["/C", "ping -n 30 127.0.0.1 > nul"])
		.With_Stdout(Output::Null)
		.With_Stderr(Output::Null);

	#[cfg(unix)]
	let Spec = Specification::New("sh")
		.With_Arguments(["-c", "sleep 30"])
		.With_Stdout(Output::Null)
		.With_Stderr(Output::Null);

	let Child = Spawn::Live(&Spec, Policy::Detached, None)
		.expect("detached child spawns live");

	let PID = Child.PID();

	drop(Child);

	tokio::time::sleep(Duration::from_millis(100)).await;

	assert!(Process_Alive(PID), "detached child {PID} must outlive the handle");

	let _ = Hosted::Process::Terminate::Tree(PID, Duration::from_millis(100));

	let _ = Wait_Dead(PID);
}

#[test]
fn Sandbox_Policy_Defaults_Builders_And_Profile_Platform_Rule() {
	let Defaults = Specification::New("cmd");

	assert!(Defaults.Process_Group, "default Unix process group is enabled");

	assert_eq!(Defaults.Memory_Limit_Bytes, None);

	assert!(!Defaults.Parent_Death_Signal);

	assert_eq!(Defaults.Sandbox_Profile, None);

	let Configured = Specification::New("cmd")
		.With_Process_Group(false)
		.With_Memory_Limit(Some(64 * 1024 * 1024))
		.With_Parent_Death_Signal(true)
		.With_Sandbox_Profile(Some(String::from("(version 1)")));

	assert!(!Configured.Process_Group);

	assert_eq!(Configured.Memory_Limit_Bytes, Some(64 * 1024 * 1024));

	assert!(Configured.Parent_Death_Signal);

	assert_eq!(Configured.Sandbox_Profile.as_deref(), Some("(version 1)"));

	#[cfg(not(target_os = "macos"))]
	{
		let Refused = Spawn::Live(&Configured, Policy::Owned, None)
			.expect_err("a sandbox profile requires macOS");

		match Refused {
			Error::Spawn { Message, .. } => {
				assert!(
					Message.contains("sandbox profile"),
					"profile refusal message was {Message:?}"
				);
			},

			Other => panic!("expected Error::Spawn, got {Other:?}"),
		}
	}
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn Unix_Sandbox_Policy_Applies_Process_Group_And_Memory_Limit() {
	let Limit = 512u64 * 1024 * 1024;

	let Spec = Specification::New("sh")
		.With_Arguments(["-c", "echo $$ $(ps -o pgid= -p $$); ulimit -v"])
		.With_Memory_Limit(Some(Limit))
		.With_Parent_Death_Signal(true)
		.With_Stdout(Output::Capture);

	let Outcome = Run::Await(&Spec, &Cancellation::New())
		.await
		.expect("sandboxed shell runs");

	assert!(Outcome.Success, "sandboxed shell exits zero: {Outcome:?}");

	let Text = Outcome.Stdout.Text();

	let mut Lines = Text.lines();

	let IDs: Vec<&str> =
		Lines.next().unwrap_or_default().split_whitespace().collect();

	assert_eq!(IDs.len(), 2, "pid and pgid output: {Text:?}");

	assert_eq!(
		IDs[0], IDs[1],
		"the child leads its own process group: {Text:?}"
	);

	let KiB: u64 = Lines.next().unwrap_or_default().trim().parse().unwrap_or(0);

	assert!(
		KiB > 0 && KiB <= Limit / 1024,
		"RLIMIT_AS is visible through ulimit -v: {Text:?}"
	);
}
