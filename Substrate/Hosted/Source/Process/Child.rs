//! # Hosted::Process::Child::Child: live child handle with pipes, PID, wait, timeout and owned/detached lifecycle
//!
//! ## Contract
//!
//! - `Spawn::Live` returns a `Child` for one long-lived or duplex process.
//!   `PID()` is the direct child process ID captured at spawn; `Ownership()`
//!   reports `Ownership::Policy::Enum::Owned` or
//!   `Ownership::Policy::Enum::Detached`; on Windows `Raw_Handle()` exposes the
//!   direct child process handle for post-spawn Job Object attachment while the
//!   child is live; `Debug` renders the PID, ownership and kill grace.
//! - `Take_Stdin`, `Take_Stdout` and `Take_Stderr` move out the blocking pipe
//!   ends; `Take_Stdin_Async`, `Take_Stdout_Async` and `Take_Stderr_Async`
//!   convert the same pipe to the Tokio asynchronous pipe type. A pipe can be
//!   taken once; `None` means that stream was not piped or was already taken.
//! - `Try_Wait` polls the direct child without blocking and settles the handle
//!   when it has exited. `Wait_Blocking` waits synchronously and settles.
//!   `Wait` waits asynchronously, draining any still-attached piped stdout and
//!   stderr into bounded `Capture`s (or forwarding `Output::Stream` chunks)
//!   while the child runs, then returns the structured `Outcome`. Pipes already
//!   taken by the caller stay caller-owned and leave the capture empty.
//! - Settlement aborts the timeout/cancellation watcher, disarms the drop
//!   guard, releases the PID-scoped named lease and, for an owned child,
//!   removes remaining Unix process-group members. A cancelled or timed-out
//!   owned child reports `Status::Cancelled` or `Status::TimedOut` and is never
//!   `Success`.
//! - `Terminate` synchronously terminates the whole tree of an owned child and
//!   kills the direct child; it is a no-op for a detached child. Dropping an
//!   unsettled owned child terminates the tree, reaps the direct child and
//!   releases its lease; dropping a detached child releases its detached lease,
//!   leaves the child running and hands the direct child to a
//!   `Hosted::Execution` background reaper when a Tokio runtime is current.
//! - The owned lease is held in `Platform::Process::Ownership::Registry` under
//!   a unique name for the child lifetime, so the host exit hook also releases
//!   it, and `Specification::Ownership_Limits` configures the lease's Windows
//!   job. If the platform refuses an unrestricted lease, the armed
//!   `Terminate::Guard` and `Terminate::Tree` remain the fallback; when
//!   `Ownership_Limits` is non-empty the lease is required, so a refused
//!   attachment kills and reaps the direct child and `Adopt` returns
//!   `Error::Spawn`.
//!
//! ## Limits
//!
//! - `Try_Wait` and `Wait_Blocking` are synchronous and do not read pipes;
//!   callers that want captured output from an untaken pipe use the async
//!   `Wait`, or take the pipe and read it themselves.
//! - Async `Wait` polls the direct child every 10 ms and requires a Tokio
//!   runtime for pipe readers and for any timeout/cancellation watcher.
//! - `Ownership::Policy::Enum::Detached` children are never signalled by this
//!   owner; a configured `Timeout` or `Cancellation` applies only to
//!   `Ownership::Policy::Enum::Owned` children. Without a current Tokio runtime
//!   a dropped detached handle cannot hand the direct child to the background
//!   reaper, so the host reaps it when it exits.
//! - A cancelled or timed-out watcher terminates the tree by PID through the
//!   same platform owner as the supervisor; descendants that leave the process
//!   group or are re-parented are outside the tree definition, matching
//!   `Terminate::Tree`.

/// Stop reason stored by the live child watcher.
const STOP_NONE: u8 = 0;

/// The cancellation token won.
const STOP_CANCELLED: u8 = 1;

/// The total deadline elapsed.
const STOP_TIMED_OUT: u8 = 2;

/// Poll interval for the async wait of a live child.
const WAIT_POLL: Duration = Duration::from_millis(10);

/// Monotonic source for unique named leases of live children.
static CHILD_SEQUENCE: crate::Identity::Counter =
	crate::Identity::Counter::New();

/// Live handle for one spawned child process.
pub struct Child {
	/// Direct child process.
	Process: Option<std::process::Child>,

	/// Direct child PID captured at spawn.
	PID: u32,

	/// Whether the host owns this child or allows it to outlive the host.
	Ownership: Policy,

	/// Grace between graceful and forced tree termination.
	KillGrace: Duration,

	/// Instant the spawn started, used for `Outcome::Elapsed`.
	Started: Instant,

	/// Stdout mode used by async `Wait` for an untaken pipe.
	Stdout_Mode: Output,

	/// Stderr mode used by async `Wait` for an untaken pipe.
	Stderr_Mode: Output,

	/// Per-stream kept-byte limit for `Output::Capture`.
	OutputLimit: usize,

	/// Unique registry name of the held lease, when attachment succeeded.
	Lease_Name: Option<String>,

	/// Armed drop guard for the owned tree-kill fallback.
	Guard: Option<Terminate::Guard>,

	/// Shared reason written by the timeout/cancellation watcher.
	Stop_Reason: Arc<AtomicU8>,

	/// Shared settlement flag checked by the watcher before it terminates.
	Finished: Arc<AtomicBool>,

	/// Timeout/cancellation watcher task.
	Watcher: Option<JoinHandle<()>>,

	/// Cached settlement outcome after the direct child has been reaped.
	Outcome: Option<Outcome>,

	/// Whether `Terminate` already killed the owned tree.
	Terminated: bool,
}

impl Child {
	/// Adopts a freshly spawned process under `Ownership`.
	pub(crate) fn Adopt(
		Process: std::process::Child,

		Specification: &Specification,

		Ownership: Policy,

		Started: Instant,

		Cancellation: Option<&Cancellation>,
	) -> Result<Self, Error> {
		let PID = Process.id();

		let Stop_Reason = Arc::new(AtomicU8::new(STOP_NONE));

		let Finished = Arc::new(AtomicBool::new(false));

		let mut Guard = if matches!(Ownership, Policy::Owned) {
			Some(Terminate::Guard::New(Some(PID), Specification.KillGrace))
		} else {
			None
		};

		let Restricted = !Specification.Ownership_Limits.Is_Empty();

		let Lease_Name = match Attach_Lease(
			PID,
			Ownership,
			Specification.KillGrace,
			Specification.Ownership_Limits,
		) {
			Ok(Name) => Name,

			Err(Why) if Restricted => {
				// A required owned-lease restriction (for example plugin
				// sandbox job limits) that cannot attach must never leave an
				// unconfined child running: disarm the drop guard, then kill and
				// reap it before failing so the reaped PID is never signalled
				// again by the guard drop.
				if let Some(Guard) = Guard.as_mut() {
					Guard.Disarm();
				}

				let mut Process = Process;

				// swallow-policy: justified: killing a child whose required
				// lease limits could not attach is the fail-closed path
				let _ = Process.kill();

				// swallow-policy: justified: reaping a killed child on the
				// fatal attach path ignores an already-reaped exit
				let _ = Process.wait();

				return Err(Error::Spawn {
					Program: Specification.Program.display().to_string(),

					Message: format!(
						"owned lease limits could not be attached: {Why}"
					),
				});
			},

			Err(_) => None,
		};

		let mut Child = Self {
			Process: Some(Process),

			PID,

			Ownership,

			KillGrace: Specification.KillGrace,

			Started,

			Stdout_Mode: Specification.Stdout.clone(),

			Stderr_Mode: Specification.Stderr.clone(),

			OutputLimit: Specification.OutputLimit,

			Lease_Name: Lease_Name.clone(),

			Guard,

			Stop_Reason: Arc::clone(&Stop_Reason),

			Finished: Arc::clone(&Finished),

			Watcher: None,

			Outcome: None,

			Terminated: false,
		};

		if matches!(Ownership, Policy::Owned)
			&& (Specification.Timeout.is_some() || Cancellation.is_some())
		{
			let Watcher_Cancel = Cancellation.cloned();

			let Watcher_Timeout = Specification.Timeout;

			let Watcher_Lease = Lease_Name;

			let Watcher_PID = PID;

			let Watcher_Grace = Specification.KillGrace;

			let Watcher_Reason = Arc::clone(&Stop_Reason);

			let Watcher_Finished = Arc::clone(&Finished);

			let Task = crate::Execution::Spawn::Owned(
				crate::Execution::Lane::ExecutionLane::Background,
				async move {
					Watch(
						Watcher_PID,
						Watcher_Grace,
						Watcher_Lease,
						Watcher_Timeout,
						Watcher_Cancel,
						Watcher_Reason,
						Watcher_Finished,
					)
					.await;
				},
			)
			.map_err(|_| {
				Error::Runtime {
					Message: String::from(
						"no Tokio runtime is current to arm the live child watcher",
					),
				}
			})?;

			Child.Watcher = Some(Task);
		}

		Ok(Child)
	}

	/// Direct child process ID.
	pub fn PID(&self) -> u32 { self.PID }

	/// Ownership policy of this child.
	pub fn Ownership(&self) -> Policy { self.Ownership }

	/// Windows direct child process handle for post-spawn job attachment.
	#[cfg(windows)]
	pub fn Raw_Handle(&self) -> Option<std::os::windows::io::RawHandle> {
		use std::os::windows::io::AsRawHandle;

		self.Process.as_ref().map(|Process| Process.as_raw_handle())
	}

	/// Moves out the blocking stdin write end.
	pub fn Take_Stdin(&mut self) -> Option<std::process::ChildStdin> {
		self.Process.as_mut().and_then(|Process| Process.stdin.take())
	}

	/// Moves out the Tokio asynchronous stdin write end.
	pub fn Take_Stdin_Async(
		&mut self,
	) -> std::io::Result<Option<tokio::process::ChildStdin>> {
		match self.Take_Stdin() {
			Some(Pipe) => tokio::process::ChildStdin::from_std(Pipe).map(Some),

			None => Ok(None),
		}
	}

	/// Moves out the blocking stdout read end.
	pub fn Take_Stdout(&mut self) -> Option<std::process::ChildStdout> {
		self.Process.as_mut().and_then(|Process| Process.stdout.take())
	}

	/// Moves out the Tokio asynchronous stdout read end.
	pub fn Take_Stdout_Async(
		&mut self,
	) -> std::io::Result<Option<tokio::process::ChildStdout>> {
		match self.Take_Stdout() {
			Some(Pipe) => tokio::process::ChildStdout::from_std(Pipe).map(Some),

			None => Ok(None),
		}
	}

	/// Moves out the blocking stderr read end.
	pub fn Take_Stderr(&mut self) -> Option<std::process::ChildStderr> {
		self.Process.as_mut().and_then(|Process| Process.stderr.take())
	}

	/// Moves out the Tokio asynchronous stderr read end.
	pub fn Take_Stderr_Async(
		&mut self,
	) -> std::io::Result<Option<tokio::process::ChildStderr>> {
		match self.Take_Stderr() {
			Some(Pipe) => tokio::process::ChildStderr::from_std(Pipe).map(Some),

			None => Ok(None),
		}
	}

	/// Polls the direct child without blocking and settles it on exit.
	pub fn Try_Wait(&mut self) -> Result<Option<Outcome>, Error> {
		if let Some(Outcome) = &self.Outcome {
			return Ok(Some(Outcome.clone()));
		}

		let Poll = match self.Process.as_mut() {
			Some(Process) => Process.try_wait(),

			None => return Ok(None),
		};

		match Poll {
			Ok(Some(Exit)) => Ok(Some(self.Settle(Exit))),

			Ok(None) => Ok(None),

			Err(Cause) => Err(Error::Wait { Message: Cause.to_string() }),
		}
	}

	/// Waits synchronously for the direct child and settles it.
	pub fn Wait_Blocking(&mut self) -> Result<Outcome, Error> {
		if let Some(Outcome) = &self.Outcome {
			return Ok(Outcome.clone());
		}

		let Wait = match self.Process.as_mut() {
			Some(Process) => Process.wait(),

			None => {
				return Err(Error::Wait {
					Message: String::from("live child handle has no process"),
				});
			},
		};

		let Exit =
			Wait.map_err(|Cause| Error::Wait { Message: Cause.to_string() })?;

		Ok(self.Settle(Exit))
	}

	/// Waits asynchronously for the direct child and drains untaken pipes.
	pub async fn Wait(&mut self) -> Result<Outcome, Error> {
		if let Some(Outcome) = &self.Outcome {
			return Ok(Outcome.clone());
		}

		let Stdout_Capture = Arc::new(Mutex::new(Capture::New()));

		let Stderr_Capture = Arc::new(Mutex::new(Capture::New()));

		let mut Stdout_Task =
			self.Spawn_Reader(true, Arc::clone(&Stdout_Capture))?;

		let mut Stderr_Task =
			match self.Spawn_Reader(false, Arc::clone(&Stderr_Capture)) {
				Ok(Task) => Task,

				Err(Cause) => {
					if let Some(Task) = Stdout_Task.take() {
						Task.abort();
					}

					return Err(Cause);
				},
			};

		let mut Outcome = match self.Wait_Settled().await {
			Ok(Outcome) => Outcome,

			Err(Cause) => {
				if let Some(Task) = Stdout_Task.take() {
					Task.abort();
				}

				if let Some(Task) = Stderr_Task.take() {
					Task.abort();
				}

				return Err(Cause);
			},
		};

		let Drain = async {
			if let Some(Task) = Stdout_Task.as_mut() {
				// swallow-policy: justified: stdout drain task outcome is
				// intentionally ignored; the grace timeout owns completion
				let _ = Task.await;
			}

			if let Some(Task) = Stderr_Task.as_mut() {
				// swallow-policy: justified: stderr drain task outcome is
				// intentionally ignored; the grace timeout owns completion
				let _ = Task.await;
			}
		};

		if tokio::time::timeout(Run::DRAIN_GRACE, Drain).await.is_err() {
			if let Some(Task) = Stdout_Task.take() {
				Task.abort();
			}

			if let Some(Task) = Stderr_Task.take() {
				Task.abort();
			}
		} else {
			Stdout_Task.take();

			Stderr_Task.take();
		}

		Outcome.Stdout = Stdout_Capture.lock().unwrap_or_else(Recover).clone();

		Outcome.Stderr = Stderr_Capture.lock().unwrap_or_else(Recover).clone();

		self.Outcome = Some(Outcome.clone());

		Ok(Outcome)
	}

	/// Synchronously terminates the whole tree of an owned child.
	pub fn Terminate(&mut self) {
		if !matches!(self.Ownership, Policy::Owned) || self.Terminated {
			return;
		}

		self.Terminated = true;

		self.Finished.store(true, Ordering::SeqCst);

		if let Some(Watcher) = self.Watcher.take() {
			Watcher.abort();
		}

		if let Some(Guard) = self.Guard.as_mut() {
			Guard.Disarm();
		}

		let Released = self.Release_Lease();

		if !Released {
			Terminate::Tree(self.PID, self.KillGrace);
		}

		if let Some(Process) = self.Process.as_mut() {
			let _ = Process.kill();
		}
	}

	/// Waits for the direct child without draining pipes.
	async fn Wait_Settled(&mut self) -> Result<Outcome, Error> {
		if let Some(Outcome) = &self.Outcome {
			return Ok(Outcome.clone());
		}

		loop {
			let Poll = match self.Process.as_mut() {
				Some(Process) => Process.try_wait(),

				None => {
					return Err(Error::Wait {
						Message: String::from(
							"live child handle has no process",
						),
					});
				},
			};

			match Poll {
				Ok(Some(Exit)) => return Ok(self.Settle(Exit)),

				Ok(None) => tokio::time::sleep(WAIT_POLL).await,

				Err(Cause) => {
					return Err(Error::Wait { Message: Cause.to_string() });
				},
			}
		}
	}

	/// Spawns one bounded reader task for an untaken piped output stream.
	fn Spawn_Reader(
		&mut self,

		Stdout: bool,

		Capture: Arc<Mutex<Capture>>,
	) -> Result<Option<JoinHandle<()>>, Error> {
		let Mode = if Stdout {
			self.Stdout_Mode.clone()
		} else {
			self.Stderr_Mode.clone()
		};

		if !matches!(
			&Mode,
			Output::Capture | Output::Discard | Output::Stream(_)
		) {
			return Ok(None);
		}

		let Limit = self.OutputLimit;

		if Stdout {
			let Some(Pipe) =
				self.Process.as_mut().and_then(|Process| Process.stdout.take())
			else {
				return Ok(None);
			};

			let Reader = tokio::process::ChildStdout::from_std(Pipe).map_err(
				|Cause| Error::Runtime { Message: Cause.to_string() },
			)?;

			let Task = crate::Execution::Spawn::Owned(
				crate::Execution::Lane::ExecutionLane::Background,
				async move {
					Run::Read_All(Reader, Mode, Limit, Capture).await;
				},
			)
			.map_err(|_| {
				Error::Runtime {
					Message: String::from(
						"no Tokio runtime is current to read live child stdout",
					),
				}
			})?;

			Ok(Some(Task))
		} else {
			let Some(Pipe) =
				self.Process.as_mut().and_then(|Process| Process.stderr.take())
			else {
				return Ok(None);
			};

			let Reader = tokio::process::ChildStderr::from_std(Pipe).map_err(
				|Cause| Error::Runtime { Message: Cause.to_string() },
			)?;

			let Task = crate::Execution::Spawn::Owned(
				crate::Execution::Lane::ExecutionLane::Background,
				async move {
					Run::Read_All(Reader, Mode, Limit, Capture).await;
				},
			)
			.map_err(|_| {
				Error::Runtime {
					Message: String::from(
						"no Tokio runtime is current to read live child stderr",
					),
				}
			})?;

			Ok(Some(Task))
		}
	}

	/// Settles the handle after the direct child exited.
	fn Settle(&mut self, Exit: std::process::ExitStatus) -> Outcome {
		if let Some(Outcome) = &self.Outcome {
			return Outcome.clone();
		}

		self.Finished.store(true, Ordering::SeqCst);

		if let Some(Watcher) = self.Watcher.take() {
			Watcher.abort();
		}

		if let Some(Guard) = self.Guard.as_mut() {
			Guard.Disarm();
		}

		let _ = self.Release_Lease();

		if matches!(self.Ownership, Policy::Owned) {
			Terminate::Reap(Some(self.PID));
		}

		let Status = match self.Stop_Reason.load(Ordering::SeqCst) {
			STOP_CANCELLED => Status::Cancelled,

			STOP_TIMED_OUT => Status::TimedOut,

			_ => Status::Exited,
		};

		let ExitCode = Exit.code();

		let Success = matches!(Status, Status::Exited) && ExitCode == Some(0);

		let Outcome = Outcome {
			Status,

			ExitCode,

			Success,

			Stdout: Capture::New(),

			Stderr: Capture::New(),

			InputError: None,

			Elapsed: self.Started.elapsed(),

			Usage: crate::Platform::Process::Usage::Struct::Struct::default(),
		};

		self.Outcome = Some(Outcome.clone());

		Outcome
	}

	/// Releases the PID-scoped named lease, returning whether it existed.
	fn Release_Lease(&mut self) -> bool {
		match self.Lease_Name.take() {
			Some(Name) => Registry::Release_PID::Fn(&Name, self.PID),

			None => false,
		}
	}
}

impl std::fmt::Debug for Child {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Child")
			.field("PID", &self.PID)
			.field("Ownership", &self.Ownership)
			.field("KillGrace", &self.KillGrace)
			.finish()
	}
}

impl Drop for Child {
	fn drop(&mut self) {
		self.Finished.store(true, Ordering::SeqCst);

		if let Some(Watcher) = self.Watcher.take() {
			Watcher.abort();
		}

		if let Some(Guard) = self.Guard.as_mut() {
			Guard.Disarm();
		}

		if matches!(self.Ownership, Policy::Owned) {
			if self.Outcome.is_none() && !self.Terminated {
				let Released = self.Release_Lease();

				if !Released {
					Terminate::Tree(self.PID, self.KillGrace);
				}

				if let Some(Process) = self.Process.as_mut() {
					let _ = Process.kill();
				}
			} else {
				let _ = self.Release_Lease();
			}

			if self.Outcome.is_none() {
				if let Some(Process) = self.Process.as_mut() {
					// swallow-policy: justified idempotent teardown: reaping
					// the direct child on drop ignores an already-reaped exit
					let _ = Process.wait();
				}
			}
		} else {
			let _ = self.Release_Lease();

			if self.Outcome.is_none() {
				if let Some(Process) = self.Process.take() {
					// swallow-policy: justified: detached reaping task spawn is
					// best-effort during teardown
					let _ = crate::Execution::Spawn::Owned(
						crate::Execution::Lane::ExecutionLane::Background,
						async move {
							// swallow-policy: justified: blocking reap spawn is
							// best-effort inside the detached teardown task
							let _ = crate::Execution::Spawn::Blocking(
								crate::Execution::Lane::ExecutionLane::Background,

								move || {
									let mut Process = Process;

									// swallow-policy: justified idempotent
									// teardown: reaping the detached child
									// ignores an already-reaped exit
									let _ = Process.wait();
								},
							)
							.await;
						},
					);
				}
			}
		}
	}
}

/// Attaches and registers one lease under a unique live-child name.
fn Attach_Lease(
	PID: u32,

	Ownership: Policy,

	Grace: Duration,

	Limits: Lease_Limits,
) -> Result<Option<String>, String> {
	let Name = format!("HostedProcessChild:{}:{PID}", CHILD_SEQUENCE.Next());

	let Held_Lease = Lease::Attach_Limited(PID, Ownership, Grace, Limits)?;

	// swallow-policy: justified: lease registry hold is best-effort
	// bookkeeping; the lease still attaches
	let _ = Registry::Hold::Fn(&Name, Held_Lease);

	Ok(Some(Name))
}

/// Waits for the owned child's cancellation or deadline, then terminates it.
async fn Watch(
	PID: u32,

	Grace: Duration,

	Lease_Name: Option<String>,

	Timeout: Option<Duration>,

	Cancellation: Option<Cancellation>,

	Stop_Reason: Arc<AtomicU8>,

	Finished: Arc<AtomicBool>,
) {
	let Deadline = Timeout
		.and_then(|Limit| tokio::time::Instant::now().checked_add(Limit));

	let Cancel_Future = async {
		match Cancellation {
			Some(Token) => {
				Token.Wait().await;
			},

			None => std::future::pending::<()>().await,
		}
	};

	tokio::pin!(Cancel_Future);

	let Deadline_Future = async {
		match Deadline {
			Some(At) => tokio::time::sleep_until(At).await,

			None => std::future::pending::<()>().await,
		}
	};

	tokio::pin!(Deadline_Future);

	let Reason = tokio::select! {
		biased;

		_ = &mut Cancel_Future => STOP_CANCELLED,

		_ = &mut Deadline_Future => STOP_TIMED_OUT,
	};

	if Finished.load(Ordering::SeqCst) {
		return;
	}

	Stop_Reason.store(Reason, Ordering::SeqCst);

	let Released = match Lease_Name {
		Some(Name) => Registry::Release_PID::Fn(&Name, PID),

		None => false,
	};

	if !Released {
		Terminate::Tree(PID, Grace);
	}
}

use std::{
	process::ExitStatus,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, AtomicU8, Ordering},
	},
	time::{Duration, Instant},
};

use tokio::task::JoinHandle;

use super::{
	Capture::Capture,
	Error::Error,
	Outcome::Outcome,
	Output::Output,
	Run,
	Specification::Specification,
	Status::Status,
	Terminate,
};
use crate::Time::Scope::Scope as Cancellation;
use crate::{
	Platform::Process::Ownership::{
		Lease::Struct as Lease,
		Limits::Struct as Lease_Limits,
		Policy::Enum as Policy,
		Registry,
	},
	Poison::Recover::Fn as Recover,
};
