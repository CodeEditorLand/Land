//! # Hosted::Process::Run: spawn, read, wait, terminate and settle one child
//!
//! ## Contract
//!
//! - `Await(&Specification, &Cancellation) -> Result<Outcome, Error>`: spawns
//!   the child through the shared command builder with `kill_on_drop`, hidden
//!   console on Windows, its own process group on Unix when `Process_Group` is
//!   set (the default) and any `Memory_Limit_Bytes`/`Parent_Death_Signal`/
//!   `Sandbox_Profile` sandbox policy, then reads stdout and stderr
//!   concurrently while selecting on cancellation, the one total deadline and
//!   the child's exit.
//! - `Await_Observed(&Specification, &Cancellation, &Observer)`: the same run
//!   with a synchronous `Observer(PID)` called immediately after a successful
//!   spawn and before any tree guard, lease or IO forwarding, so a supervisor
//!   can attach its named lease and publish the PID before descendants or
//!   output exist. `Await` is `Await_Observed` with a no-op observer.
//! - The first of cancellation, deadline or natural exit settles the run;
//!   cancellation wins ties. Cancellation and timeout terminate the tree via
//!   `Terminate::Stop_Async`, reap the child, drain readers for at most
//!   `Drain_Grace` and report `Status::Cancelled` or `Status::TimedOut`.
//! - A natural exit reports the real exit code, kills remaining Unix
//!   process-group members and drains readers. On Windows the child is also
//!   attached to a kill-on-close job lease, so closing it at the end of the run
//!   terminates descendants that outlived the direct child.
//! - `Block(&Specification, &Cancellation)`: runs `Await` on a private named
//!   thread with a current-thread Tokio runtime and joins it, so synchronous
//!   callers (including callers already inside a Tokio runtime or blocking
//!   pool) get the same outcome without nesting runtimes on the caller thread.
//! - Dropping the `Await` future aborts readers and drops the armed tree guard,
//!   which terminates the whole tree synchronously; `kill_on_drop` on the Tokio
//!   child then reaps the direct child.
//! - `Capture` readers keep at most `OutputLimit` bytes, keep counting `Total`
//!   and keep draining after truncation, so a chatty child never blocks on a
//!   full pipe. `Stream` senders await bounded-channel capacity.
//! - `Stdin::Bytes` spawns an owned writer task that writes the bytes and
//!   closes the pipe; it runs concurrently with stdout/stderr readers, is
//!   aborted with them on drop or termination, and any write error is reported
//!   as `Outcome::InputError` rather than failing the run.
//! - `Stdin::Piped` pipes stdin and keeps the write end open for the whole run
//!   without writing; the handle closes when the run settles or its future is
//!   dropped.
//! - `Outcome::Usage` records the child aggregate through
//!   `Platform::Process::Usage`: Windows reads the owned job lease accounting
//!   before it drops, Unix subtracts reaped-child snapshots around the wait,
//!   and other targets leave `None` fields.
//!
//! ## Limits
//!
//! - Spawn and wait failures are `Error::Spawn` and `Error::Wait`; a kill
//!   command that fails is ignored because the direct child is still killed and
//!   reaped.
//! - `Block` waits for its worker even if the caller stops polling; it cannot
//!   be cancelled by dropping its future, only through the token.
//! - Reader drain is bounded: a stream still open after `Drain_Grace` has its
//!   reader aborted and its partial capture returned.

/// Bytes requested from one pipe read; also the maximum forwarded chunk.
const CHUNK: usize = 8192;

/// How long readers may keep draining after the child or tree is gone.
pub(crate) const DRAIN_GRACE: Duration = Duration::from_millis(200);

/// Runs `Specification` to a structured outcome asynchronously.
pub async fn Await(
	Specification: &Specification,

	Cancel: &Cancellation,
) -> Result<Outcome, Error> {
	Await_Observed(Specification, Cancel, &|_PID: u32| {}).await
}

/// Runs `Specification` and reports the spawned PID to `Observed` immediately
/// after a successful spawn.
pub async fn Await_Observed(
	Specification: &Specification,

	Cancel: &Cancellation,

	Observed: &(dyn Fn(u32) + Send + Sync),
) -> Result<Outcome, Error> {
	let Started = Instant::now();

	#[cfg(all(unix, not(target_family = "wasm")))]
	let Before_Children = crate::Platform::Process::Usage::Read_Children::Fn();

	let mut Spawn = Command::from(super::Spawn::Build_Command(Specification)?);

	Spawn.kill_on_drop(true);

	let mut Child = Spawn.spawn().map_err(|Cause| {
		Error::Spawn {
			Program: Specification.Program.display().to_string(),
			Message: Cause.to_string(),
		}
	})?;

	let PID = Child.id();

	Observed(PID.unwrap_or(0));

	let mut Guard = Terminate::Guard::New(PID, Specification.KillGrace);

	// Windows: retain a kill-on-close job lease for the child's whole tree so
	// a natural exit, timeout, cancellation, drop or host exit cannot leave
	// descendants behind. Failure to attach keeps the existing tree guard and
	// direct-child kill as the fallback.
	#[cfg(windows)]
	let Process_Lease = PID.and_then(|PID| {
		crate::Platform::Process::Ownership::Lease::Struct::Attach(
			PID,
			crate::Platform::Process::Ownership::Policy::Enum::Owned,
			Specification.KillGrace,
		)
		.ok()
	});

	let Input_Error = Arc::new(Mutex::new(None::<String>));

	let mut Input_Handle = Child.stdin.take();

	let mut Input_Task = Spawn_Writer(
		match &Specification.Stdin {
			Stdin::Piped => None,

			_ => Input_Handle.take(),
		},
		&Specification.Stdin,
		Arc::clone(&Input_Error),
	);

	// `Stdin::Piped` keeps the write end open for the whole run: the handle
	// lives until `Await_Observed` returns or its future is dropped.
	let _Held_Input = Input_Handle;

	let Stdout = Arc::new(Mutex::new(Capture::New()));

	let Stderr = Arc::new(Mutex::new(Capture::New()));

	let mut Stdout_Task = Spawn_Reader(
		Child.stdout.take(),
		Specification.Stdout.clone(),
		Specification.OutputLimit,
		Arc::clone(&Stdout),
	);

	let mut Stderr_Task = Spawn_Reader(
		Child.stderr.take(),
		Specification.Stderr.clone(),
		Specification.OutputLimit,
		Arc::clone(&Stderr),
	);

	let Deadline = Specification
		.Timeout
		.and_then(|Timeout| tokio::time::Instant::now().checked_add(Timeout));

	enum Stop {
		Exited(std::io::Result<ExitStatus>),

		Cancelled,

		TimedOut,
	}

	let Stop = {
		let Wait = Child.wait();

		tokio::pin!(Wait);

		let Deadline_Future = async {
			match Deadline {
				Some(At) => tokio::time::sleep_until(At).await,

				None => std::future::pending::<()>().await,
			}
		};

		tokio::pin!(Deadline_Future);

		tokio::select! {
			biased;

			_ = Cancel.Wait() => Stop::Cancelled,

			_ = &mut Deadline_Future => Stop::TimedOut,

			Result = &mut Wait => Stop::Exited(Result),
		}
	};

	let mut Settled = Status::Exited;

	let Exit = match Stop {
		Stop::Exited(Result) => Result,

		Stop::Cancelled => {
			Settled = Status::Cancelled;

			Terminate::Stop_Async(&mut Child, PID, Specification.KillGrace)
				.await
		},

		Stop::TimedOut => {
			Settled = Status::TimedOut;

			Terminate::Stop_Async(&mut Child, PID, Specification.KillGrace)
				.await
		},
	};

	if matches!(Settled, Status::Exited) {
		if Exit.is_err() {
			// The wait itself failed: make sure the child and its tree do
			// not outlive the error path.
			let _ =
				Terminate::Stop_Async(&mut Child, PID, Specification.KillGrace)
					.await;
		} else {
			Terminate::Reap(PID);
		}
	}

	Guard.Disarm();

	Drain(&mut Stdout_Task, &mut Stderr_Task, &mut Input_Task).await;

	let Exit =
		Exit.map_err(|Cause| Error::Wait { Message: Cause.to_string() })?;

	let ExitCode = Exit.code();

	let Success = matches!(Settled, Status::Exited) && ExitCode == Some(0);

	let Stdout = Stdout.lock().unwrap_or_else(Recover).clone();

	let Stderr = Stderr.lock().unwrap_or_else(Recover).clone();

	let InputError = Input_Error.lock().unwrap_or_else(Recover).clone();

	#[cfg(windows)]
	let Usage = match &Process_Lease {
		Some(Lease) => Lease.Usage(),

		None => crate::Platform::Process::Usage::Struct::Struct::default(),
	};

	#[cfg(all(unix, not(target_family = "wasm")))]
	let Usage = crate::Platform::Process::Usage::Subtract::Fn(
		Before_Children,
		crate::Platform::Process::Usage::Read_Children::Fn(),
	);

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	let Usage = crate::Platform::Process::Usage::Struct::Struct::default();

	Ok(Outcome {
		Status: Settled,
		ExitCode,
		Success,
		Stdout,
		Stderr,
		InputError,
		Elapsed: Started.elapsed(),
		Usage,
	})
}

/// Runs `Specification` on a private runtime thread and blocks for the outcome.
pub fn Block(
	Specification: &Specification,

	Cancel: &Cancellation,
) -> Result<Outcome, Error> {
	let Owned_Specification = Specification.clone();

	let Owned_Cancel = Cancel.clone();

	let Worker = std::thread::Builder::new()
		.name(String::from("HostedProcessBlock"))
		.spawn(move || -> Result<Outcome, Error> {
			let Runtime = tokio::runtime::Builder::new_current_thread()
				.enable_all()
				.build()
				.map_err(|Cause| {
					Error::Runtime { Message: Cause.to_string() }
				})?;

			Runtime.block_on(Await(&Owned_Specification, &Owned_Cancel))
		})
		.map_err(|Cause| Error::Runtime { Message: Cause.to_string() })?;

	match Worker.join() {
		Ok(Result) => Result,

		Err(_) => {
			Err(Error::Runtime {
				Message: String::from("blocking process worker panicked"),
			})
		},
	}
}

/// Owns one reader task and aborts it if the run future is dropped.
struct Abort_On_Drop {
	/// Reader task, if this stream is piped.
	Task: Option<JoinHandle<()>>,
}

impl Abort_On_Drop {
	/// A slot with no task (inherited stream).
	fn Empty() -> Self { Self { Task: None } }

	/// Takes the task handle out, leaving the slot empty.
	fn Take(&mut self) -> Option<JoinHandle<()>> { self.Task.take() }
}

impl Drop for Abort_On_Drop {
	fn drop(&mut self) {
		if let Some(Task) = self.Task.take() {
			Task.abort();
		}
	}
}

/// Spawns a reader for one piped stream; inherited streams have no task.
fn Spawn_Reader<R>(
	Stream: Option<R>,

	Mode: Output,

	Limit: usize,

	Capture: Arc<Mutex<Capture>>,
) -> Abort_On_Drop
where
	R: AsyncRead + Unpin + Send + 'static, {
	let Some(Reader) = Stream else {
		return Abort_On_Drop::Empty();
	};

	let Task = tokio::spawn(async move {
		Read_All(Reader, Mode, Limit, Capture).await;
	});

	Abort_On_Drop { Task: Some(Task) }
}

/// Spawns the stdin writer for `Stdin::Bytes`; other modes have no task.
fn Spawn_Writer(
	Sink: Option<tokio::process::ChildStdin>,

	Mode: &Stdin,

	Slot: Arc<Mutex<Option<String>>>,
) -> Abort_On_Drop {
	let Stdin::Bytes(Bytes) = Mode else {
		return Abort_On_Drop::Empty();
	};

	let Some(mut Sink) = Sink else {
		return Abort_On_Drop::Empty();
	};

	let Bytes = Bytes.to_vec();

	let Task = tokio::spawn(async move {
		use tokio::io::AsyncWriteExt;

		if let Err(Cause) = Sink.write_all(&Bytes).await {
			*Slot.lock().unwrap_or_else(Recover) = Some(Cause.to_string());
		}

		let _ = Sink.shutdown().await;
	});

	Abort_On_Drop { Task: Some(Task) }
}

/// Reads one stream to EOF, applying the capture limit and stream forwarding.
pub(crate) async fn Read_All<R>(
	mut Reader: R,

	Mode: Output,

	Limit: usize,

	Capture: Arc<Mutex<Capture>>,
) where
	R: AsyncRead + Unpin, {
	let mut Buffer = vec![0u8; CHUNK];

	let mut Sender = match &Mode {
		Output::Stream(Sender) => Some(Sender.clone()),

		_ => None,
	};

	let Keeps_Bytes = matches!(&Mode, Output::Capture);

	let Counts_Only = matches!(&Mode, Output::Discard | Output::Stream(_));

	loop {
		let Read = match Reader.read(&mut Buffer).await {
			Ok(0) | Err(_) => break,

			Ok(Read) => Read,
		};

		{
			let mut Guard = Capture.lock().unwrap_or_else(Recover);

			if Keeps_Bytes {
				Guard.Push(&Buffer[..Read], Limit);
			} else if Counts_Only {
				Guard.Count(&Buffer[..Read]);
			}
		}

		if let Some(Channel) = Sender.clone() {
			let Chunk = Buffer[..Read].to_vec();

			if Channel.send(Chunk).await.is_err() {
				Sender = None;
			}
		}
	}
}

/// Waits for reader and writer tasks up to `DRAIN_GRACE`, then aborts what
/// remains.
async fn Drain(
	Stdout: &mut Abort_On_Drop,

	Stderr: &mut Abort_On_Drop,

	Input: &mut Abort_On_Drop,
) {
	let Wait = async {
		if let Some(Task) = Stdout.Task.as_mut() {
			let _ = Task.await;
		}

		if let Some(Task) = Stderr.Task.as_mut() {
			let _ = Task.await;
		}

		if let Some(Task) = Input.Task.as_mut() {
			let _ = Task.await;
		}
	};

	if tokio::time::timeout(DRAIN_GRACE, Wait).await.is_err() {
		if let Some(Task) = Stdout.Take() {
			Task.abort();
		}

		if let Some(Task) = Stderr.Take() {
			Task.abort();
		}

		if let Some(Task) = Input.Take() {
			Task.abort();
		}
	} else {
		Stdout.Take();

		Stderr.Take();

		Input.Take();
	}
}

use std::{
	process::ExitStatus,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use tokio::{
	io::{AsyncRead, AsyncReadExt},
	process::Command,
	task::JoinHandle,
};

use super::{
	Capture::Capture,
	Error::Error,
	Outcome::Outcome,
	Output::Output,
	Specification::Specification,
	Status::Status,
	Stdin::Stdin,
	Terminate,
};
use crate::Time::Scope::Scope as Cancellation;
use crate::Poison::Recover::Fn as Recover;
