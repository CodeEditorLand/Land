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
//!
//! ## Limits
//!
//! - Uses the host shell (`cmd /C` on Windows, `sh -c` on Unix) and
//!   `powershell` for the Windows sleeping tree; tests are native-only and
//!   spawn real short-lived processes.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::time::{Duration, Instant};

use Hosted::Process::{
	Cancellation,
	Capture,
	Error,
	Output,
	Run,
	Specification,
	Status,
	Stdin,
};

use tokio::sync::mpsc;

/// A shell command specification for `Script`.
fn Shell_Specification(Script:&str) -> Specification {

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
fn Tree_Specification(Stdout:Output) -> Specification {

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
	Receiver:&mut mpsc::Receiver<Vec<u8>>,

	Buffer:&mut String,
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

/// Whether `PID` still names a live process.
fn Process_Alive(PID:u32) -> bool {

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
fn Wait_Dead(PID:u32) -> bool {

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

	let Unique = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Elapsed| Elapsed.as_nanos())
		.unwrap_or(0);

	let Directory = std::env::temp_dir()
		.join(format!("hosted-process-test-{}-{Unique}", std::process::id()));

	std::fs::create_dir_all(&Directory).expect("create scratch directory");

	Directory
}

/// A specification that echoes `Bytes` from stdin to stdout and exits.
fn Stdin_Echo_Specification(Bytes:Vec<u8>) -> Specification {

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

	let Lines:Vec<String> = Outcome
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

	let Lines:Vec<&str> = String::from_utf8_lossy(&All)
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

	let Spec = Shell_Specification("echo observed");

	let Observer = move |PID:u32| {
		Observer_Observed.store(PID, Ordering::SeqCst);

		Observer_Calls.fetch_add(1, Ordering::SeqCst);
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
