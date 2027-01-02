//! # Hosted::Platform::Process::Supervisor::Runtime: named supervisor table, actor and handle
//!
//! ## Contract
//!
//! - `Start(Specification) -> Result<Handle, Start_Error>`: creates or reuses
//!   the named supervisor, atomically begins a generation, spawns one actor
//!   task built on `Hosted::Process::Run::Await_Observed`, and resolves once
//!   the spawn observer reported the direct child PID. Starting a name that is
//!   already `Starting` or `Ready` adopts and returns the existing handle
//!   (single owner: never two children for one name); `Stopping` is refused
//!   with `Start_Error::Stopping`; a spawn failure is `Start_Error::Spawn`.
//! - The observer runs immediately after spawn, before any IO forwarding: it
//!   attaches the lease (`Ownership::Policy::Enum::Owned` into the named
//!   `Ownership::Registry`, or a PID-only `Ownership::Policy::Enum::Detached`
//!   record), stores the PID, emits `Spawned` (or
//!   `Lease_Failed`), answers the caller's oneshot and starts the readiness
//!   probe task (or settles `Ready` immediately for `Readiness_Probe::
//!   Immediate`).
//! - The actor runs the child through `Run::Await_Observed` with
//!   `Output::Stream` pipes, two bounded log pumps (one per stream), a
//!   per-attempt `AtomicU64` sequence and a `<Name>#g<Generation>` correlation.
//!   It releases the named lease PID-scoped when the run settles, emits
//!   `Exited` before the snapshot leaves the running phase, then applies
//!   `Decide_Restart` and emits `Restart_Scheduled` or `Restart_Refused`.
//!   `Request_Stop` (sync) cancels the active run, releases the named lease and
//!   calls `Native::Terminate_Tree::Fn` as the fallback; the actor then emits
//!   `Stopped`.
//!   `Stop`/`Wait_Stopped` await settlement.
//! - `Stop_All() -> usize` stops every named supervisor in ascending
//!   `(Shutdown_Order, Name)` order, sequentially, each bounded by a 5 s settle
//!   timeout, and returns how many were active or backing off.
//! - Named control functions (`Allow_Restart`, `Suppress_Restart`,
//!   `Prepare_Reload_Restart`, `Cancel_Reload_Restart`, `Begin_Restart`,
//!   `End_Restart`, `Schedule_Reload_Restart`) operate on the persistent
//!   per-name state, so a restart budget, suppression and force flags survive
//!   exits and relaunches exactly as the Mountain Cocoon lifecycle expects.
//! - `Snapshot(Name) -> Option<Supervisor_Snapshot>`, `Is_Running(Name)`,
//!   `Handle(Name)` and `Stop(Name)` are read/control helpers over the table.
//!
//! ## Limits
//!
//! - The table is in-process and never evicts entries; one `Arc` per distinct
//!   name lives for the host lifetime (a handful of product children).
//! - `Event_Sink` is called synchronously without holding the state lock; a
//!   sink that blocks stalls log pumps and backpressures the child's pipes.
//! - `Stop_All` awaits each child's settlement up to 5 s; a process that
//!   ignores tree termination keeps its `Stopping` phase until the runner
//!   returns and the caller continues to the next name.

/// Maximum bytes kept for one unterminated log line before it is flushed.
const MAX_LOG_LINE: usize = 1024 * 1024;

/// Per-child settlement bound used by `Stop_All`.
const STOP_SETTLE: Duration = Duration::from_secs(5);

/// Why `Start` did not return a running child handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start_Error {
	/// The program could not be spawned; `Message` is the OS error text.
	Spawn {
		/// Program text as requested.
		Program: String,

		/// Operating-system error text.
		Message: String,
	},

	/// A previous generation of this name is still being stopped.
	Stopping {
		/// Stable child identity.
		Name: String,
	},

	/// The attempt ended before it could report a spawn.
	Unavailable {
		/// Failure text.
		Message: String,
	},
}

impl std::fmt::Display for Start_Error {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Spawn { Message, .. } => write!(Formatter, "{Message}"),

			Self::Stopping { Name } => {
				write!(Formatter, "supervised child {Name} is still stopping")
			},

			Self::Unavailable { Message } => write!(Formatter, "{Message}"),
		}
	}
}

impl std::error::Error for Start_Error {}

/// Cloneable handle to one named supervisor.
#[derive(Clone)]
pub struct Handle {
	Inner: Arc<Supervisor_Inner>,
}

impl Handle {
	/// Stable child identity.
	pub fn Name(&self) -> String { self.Inner.Name.clone() }

	/// Direct child PID while running.
	pub fn PID(&self) -> Option<u32> { Lock(&self.Inner.State).PID }

	/// Typed snapshot of the named supervisor state.
	pub fn Snapshot(&self) -> Supervisor_Snapshot {
		Lock(&self.Inner.State).Snapshot()
	}

	/// Waits until the current generation is ready or terminally failed.
	pub async fn Wait_Ready(&self) -> Result<(), Readiness_Failure> {
		Wait_Ready_Inner(&self.Inner).await
	}

	/// Synchronously requests stop of the active child or pending backoff.
	pub fn Request_Stop(&self) { Request_Stop_Inner(&self.Inner); }

	/// Requests stop and awaits settlement.
	pub async fn Stop(&self) {
		Request_Stop_Inner(&self.Inner);

		Wait_Stopped_Inner(&self.Inner).await;
	}

	/// Waits until the named supervisor is settled (`Stopped`, `Failed` or
	/// `Idle`).
	pub async fn Wait_Stopped(&self) { Wait_Stopped_Inner(&self.Inner).await; }
}

/// One active attempt's cancellation control.
struct Attempt_Control {
	/// Generation this control belongs to.
	Generation: u32,

	/// Cancellation token of the running `Run::Await_Observed` call.
	Cancellation: Cancellation,
}

/// Shared state of one named supervisor.
pub(crate) struct Supervisor_Inner {
	/// Stable child identity.
	Name: String,

	/// Typed state machine, guarded by a short-lived standard mutex.
	State: Mutex<Supervisor_State>,

	/// Most recent correlated event sink.
	Sink: Mutex<Option<Event_Sink>>,

	/// Cancellation control of the active generation.
	Active: Mutex<Option<Attempt_Control>>,

	/// Wakes `Wait_Ready` and `Wait_Stopped` on every state transition.
	Changed: Notify,
}

impl Supervisor_Inner {
	/// Idle supervisor state for `Name`.
	fn New(Name: &str) -> Self {
		Self {
			Name: Name.to_string(),

			State: Mutex::new(Supervisor_State::New(Name)),

			Sink: Mutex::new(None),

			Active: Mutex::new(None),

			Changed: Notify::new(),
		}
	}
}

/// One-shot sender used to report the spawn outcome to `Start`.
type Spawn_Slot = Arc<Mutex<Option<oneshot::Sender<Result<u32, Start_Error>>>>>;

/// Process-wide named supervisor table.
static TABLE: LazyLock<Mutex<BBTreeMap<String, Arc<Supervisor_Inner>>>> =
	LazyLock::new(|| Mutex::new(BBTreeMap::new()));

/// Locks a standard mutex, recovering a poisoned guard.
fn Lock<Value>(Mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
	Mutex.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

/// Returns the named supervisor, creating an idle entry when absent.
fn Entry(Name: &str) -> Arc<Supervisor_Inner> {
	let mut Table = Lock(&TABLE);

	let Inner: &Arc<Supervisor_Inner> = Table
		.entry(Name.to_string())
		.or_insert_with(|| Arc::new(Supervisor_Inner::New(Name)));

	Arc::clone(Inner)
}

/// Returns the named supervisor when it has ever been started or controlled.
fn Lookup(Name: &str) -> Option<Arc<Supervisor_Inner>> {
	Lock(&TABLE).get(Name).map(Arc::clone)
}

/// Starts one generation of `Specification` and resolves after spawn.
pub async fn Start(
	Specification: ChildSpecification,
) -> Result<Handle, Start_Error> {
	let Inner = Entry(&Specification.Name);

	let Now = tokio::time::Instant::now();

	let (Generation, Adopt) = {
		let mut State = Lock(&Inner.State);

		match State.Phase {
			Phase::Starting | Phase::Ready => (State.Generation, true),

			Phase::Stopping => {
				return Err(Start_Error::Stopping {
					Name: Specification.Name.clone(),
				});
			},

			_ => {
				// The actor of a previous generation may still be settling
				// after a stop that timed out (for example a hard-kill path
				// that queued a reload while the old runner had not returned).
				// Never start a second actor for the same name while the
				// previous one still owns its cancellation slot.
				if Lock(&Inner.Active).is_some()
					|| (State.Restart_Suppressed && State.Restart_In_Progress)
				{
					return Err(Start_Error::Stopping {
						Name: Specification.Name.clone(),
					});
				}

				State.Begin_Attempt(&Specification, Now);

				(State.Generation, false)
			},
		}
	};

	if Adopt {
		return Ok(Handle { Inner });
	}

	*Lock(&Inner.Sink) = Some(Specification.Event_Sink.clone());

	let Cancel = Cancellation::New();

	*Lock(&Inner.Active) =
		Some(Attempt_Control { Generation, Cancellation: Cancel.clone() });

	let (Spawn_Tx, Spawn_Rx) = oneshot::channel::<Result<u32, Start_Error>>();

	let Spawn_Slot: Spawn_Slot = Arc::new(Mutex::new(Some(Spawn_Tx)));

	let Actor_Inner = Arc::clone(&Inner);

	let Actor_Specification = Specification.clone();

	let Actor_Cancel = Cancel.clone();

	tokio::spawn(async move {
		Run_Attempt(
			Actor_Inner,
			Actor_Specification,
			Actor_Cancel,
			Generation,
			Spawn_Slot,
		)
		.await;
	});

	match Spawn_Rx.await {
		Ok(Ok(_PID)) => Ok(Handle { Inner }),

		Ok(Err(Error)) => Err(Error),

		Err(_) => {
			Err(Start_Error::Unavailable {
				Message: String::from(
					"supervisor attempt ended before reporting spawn",
				),
			})
		},
	}
}

/// Returns the handle of a named supervisor that exists in the table.
pub fn Handle(Name: &str) -> Option<Handle> {
	Lookup(Name).map(|Inner| Handle { Inner })
}

/// Typed snapshot of a named supervisor, when it exists.
pub fn Snapshot(Name: &str) -> Option<Supervisor_Snapshot> {
	Lookup(Name).map(|Inner| Lock(&Inner.State).Snapshot())
}

/// Whether a named supervisor currently has an observable child.
pub fn Is_Running(Name: &str) -> bool {
	Lookup(Name).map(|Inner| Lock(&Inner.State).Is_Running()).unwrap_or(false)
}

/// Synchronously requests stop of a named supervisor's active child.
pub fn Stop(Name: &str) -> bool {
	match Lookup(Name) {
		Some(Inner) => {
			Request_Stop_Inner(&Inner);

			true
		},

		None => false,
	}
}

/// Requests stop and waits up to the settle bound for one named child.
pub async fn Stop_And_Wait(Name: &str) -> bool {
	match Lookup(Name) {
		Some(Inner) => {
			Request_Stop_Inner(&Inner);

			let _ =
				tokio::time::timeout(STOP_SETTLE, Wait_Stopped_Inner(&Inner))
					.await;

			true
		},

		None => false,
	}
}

/// Stops every named supervisor in ascending `(Shutdown_Order, Name)` order.
pub async fn Stop_All() -> usize {
	let Entries = Lookup_All();

	let mut Ordered: Vec<(u32, String, Arc<Supervisor_Inner>)> = Entries
		.into_iter()
		.map(|Inner| {
			let Order = Lock(&Inner.State).Shutdown_Order;

			(Order, Inner.Name.clone(), Inner)
		})
		.collect();

	Ordered.sort_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
	});

	let mut Stopped = 0usize;

	for (_, _, Inner) in Ordered {
		let Active = {
			let State = Lock(&Inner.State);

			matches!(
				State.Phase,
				Phase::Starting
					| Phase::Ready
					| Phase::Stopping
					| Phase::Backing_Off
			)
		};

		Request_Stop_Inner(&Inner);

		let _ =
			tokio::time::timeout(STOP_SETTLE, Wait_Stopped_Inner(&Inner)).await;

		if Active {
			Stopped += 1;
		}
	}

	Stopped
}

/// Snapshot of every named supervisor entry.
fn Lookup_All() -> Vec<Arc<Supervisor_Inner>> {
	Lock(&TABLE).values().map(Arc::clone).collect()
}

/// Waits until the named supervisor has settled.
pub async fn Wait_Stopped(Name: &str) {
	if let Some(Inner) = Lookup(Name) {
		Wait_Stopped_Inner(&Inner).await;
	}
}

/// Re-enables automatic restarts and resets the budget for `Name`.
pub fn Allow_Restart(Name: &str) { Lock(&Entry(Name).State).Allow_Restart(); }

/// Marks the next exit of `Name` as deliberate.
pub fn Suppress_Restart(Name: &str) {
	Lock(&Entry(Name).State).Suppress_Restart();
}

/// Clears suppression and arms one forced reload restart for `Name`.
pub fn Prepare_Reload_Restart(Name: &str) {
	Lock(&Entry(Name).State).Prepare_Reload_Restart();
}

/// Drops a failed reload's one-shot force request for `Name`.
pub fn Cancel_Reload_Restart(Name: &str) {
	Lock(&Entry(Name).State).Cancel_Reload_Restart();
}

/// Atomically asks to begin a respawn of `Name`.
pub fn Begin_Restart(Name: &str) -> Restart_Begin {
	Lock(&Entry(Name).State).Begin_Restart()
}

/// Finishes a respawn attempt of `Name`.
pub fn End_Restart(Name: &str, Success: bool) {
	Lock(&Entry(Name).State).End_Restart(Success);
}

/// Queues a reload respawn of `Name` after `Delay` and emits
/// `Restart_Scheduled` through the last installed sink.
pub fn Schedule_Reload_Restart(Name: &str, Delay: Duration) {
	let Inner = Entry(Name);

	let Now = tokio::time::Instant::now();

	let (Decision, Sink) = {
		let mut State = Lock(&Inner.State);

		let Decision = State.Schedule_Reload_Restart(Delay, Now);

		let Sink = Lock(&Inner.Sink).clone();

		(Decision, Sink)
	};

	if let (Some(Sink), Restart_Decision::Restart_After { Attempt, Delay }) =
		(Sink, Decision)
	{
		Sink(Supervisor_Event::Restart_Scheduled {
			Name: Name.to_string(),

			Attempt,

			Delay,
		});
	}

	Inner.Changed.notify_waiters();
}

/// Waits until the named generation is ready or terminally settled.
async fn Wait_Ready_Inner(
	Inner: &Arc<Supervisor_Inner>,
) -> Result<(), Readiness_Failure> {
	loop {
		let Notified = Inner.Changed.notified();

		tokio::pin!(Notified);

		Notified.as_mut().enable();

		{
			let State = Lock(&Inner.State);

			match State.Phase {
				Phase::Ready => return Ok(()),

				Phase::Starting => {},

				_ => {
					let Last_Error =
						State.Last_Error.clone().unwrap_or_else(|| {
							if matches!(
								State.Readiness,
								Readiness_State::Failed
							) {
								String::from("readiness failed")
							} else {
								String::from("process ended before readiness")
							}
						});

					return Err(Readiness_Failure {
						Timeout: State.Readiness_Timeout,

						Last_Error,
					});
				},
			}
		}

		Notified.await;
	}
}

/// Waits until the named supervisor leaves every active or backoff phase.
async fn Wait_Stopped_Inner(Inner: &Arc<Supervisor_Inner>) {
	loop {
		let Notified = Inner.Changed.notified();

		tokio::pin!(Notified);

		Notified.as_mut().enable();

		{
			let State = Lock(&Inner.State);

			if !matches!(
				State.Phase,
				Phase::Starting
					| Phase::Ready
					| Phase::Stopping
					| Phase::Backing_Off
			) {
				return;
			}
		}

		Notified.await;
	}
}

/// Synchronously requests stop: cancels the active attempt, releases the
/// PID-scoped named lease and calls the tree fallback.
fn Request_Stop_Inner(Inner: &Arc<Supervisor_Inner>) {
	let (Effect, Cancel, Grace) = {
		let mut State = Lock(&Inner.State);

		let Grace = State.Stop_Grace;

		let Effect = State.Request_Stop();

		let Cancel = Lock(&Inner.Active)
			.as_ref()
			.map(|Attempt| Attempt.Cancellation.clone());

		(Effect, Cancel, Grace)
	};

	if let Stop_Effect::Cancel_Child { PID } = Effect {
		if let Some(Cancel) = Cancel {
			Cancel.Cancel();
		}

		if let Some(PID) = PID {
			let _ = Registry::Release_PID::Fn(&Inner.Name, PID);

			let _ = Terminate_Tree(PID, Grace);
		}
	}

	Inner.Changed.notify_waiters();
}

/// Runs one generation: spawn observer, streamed log pumps and settlement.
async fn Run_Attempt(
	Inner: Arc<Supervisor_Inner>,

	Specification: ChildSpecification,

	Cancel: Cancellation,

	Generation: u32,

	Spawn_Slot: Spawn_Slot,
) {
	let Name = Specification.Name.clone();

	let Sink = Specification.Event_Sink.clone();

	let (Stdout_Tx, Stdout_Rx) =
		mpsc::channel::<Vec<u8>>(Specification.Log_Capacity.max(1));

	let (Stderr_Tx, Stderr_Rx) =
		mpsc::channel::<Vec<u8>>(Specification.Log_Capacity.max(1));

	let mut Command = Specification.Command.clone();

	let Stdout_Inherited = matches!(&Command.Stdout, Output::Inherit);

	let Stderr_Inherited = matches!(&Command.Stderr, Output::Inherit);

	if !Stdout_Inherited {
		Command.Stdout = Output::Stream(Stdout_Tx);
	}

	if !Stderr_Inherited {
		Command.Stderr = Output::Stream(Stderr_Tx);
	}

	let Sequence = Arc::new(AtomicU64::new(0));

	let PID_Slot = Arc::new(AtomicU32::new(0));

	let Correlation = format!("{Name}#g{Generation}");

	let Stdout_Pump = if Stdout_Inherited {
		None
	} else {
		Some(tokio::spawn(Pump_Logs(
			Stdout_Rx,
			Log_Stream::Stdout,
			Sink.clone(),
			Name.clone(),
			Correlation.clone(),
			Generation,
			Arc::clone(&Sequence),
			Arc::clone(&PID_Slot),
		)))
	};

	let Stderr_Pump = if Stderr_Inherited {
		None
	} else {
		Some(tokio::spawn(Pump_Logs(
			Stderr_Rx,
			Log_Stream::Stderr,
			Sink.clone(),
			Name.clone(),
			Correlation.clone(),
			Generation,
			Arc::clone(&Sequence),
			Arc::clone(&PID_Slot),
		)))
	};

	let Observer_Inner = Arc::clone(&Inner);

	let Observer_Specification = Specification.clone();

	let Observer_Cancel = Cancel.clone();

	let Observer_Sink = Sink.clone();

	let Actor_Sink = Sink.clone();

	let Observer_Name = Name.clone();

	let Observer_Correlation = Correlation.clone();

	let Observer_Spawn_Slot = Arc::clone(&Spawn_Slot);

	let Observer_PID_Slot = Arc::clone(&PID_Slot);

	let Observer = move |PID: u32| {
		if PID == 0 {
			return;
		}

		Observer_PID_Slot.store(PID, Ordering::Relaxed);

		let Lease_Attached = match Lease::Attach(
			PID,
			Observer_Specification.Ownership,
			Observer_Specification.Lease_Grace,
		) {
			Ok(Held_Lease) => {
				let _ = Registry::Hold::Fn(&Observer_Name, Held_Lease);

				true
			},

			Err(Message) => {
				(Observer_Sink)(Supervisor_Event::Lease_Failed {
					Name: Observer_Name.clone(),

					PID,

					Message,
				});

				false
			},
		};

		let Now = tokio::time::Instant::now();

		let Immediate = matches!(
			&Observer_Specification.Readiness,
			Readiness_Probe::Immediate
		);

		{
			let mut State = Lock(&Observer_Inner.State);

			State.Note_Spawned(PID, Immediate, Now);
		}

		(Observer_Sink)(Supervisor_Event::Spawned {
			Name: Observer_Name.clone(),

			PID,

			Generation,

			Correlation: Observer_Correlation.clone(),

			Lease_Attached,
		});

		if let Some(Sender) = Lock(&Observer_Spawn_Slot).take() {
			let _ = Sender.send(Ok(PID));
		}

		if Immediate {
			(Observer_Sink)(Supervisor_Event::Ready {
				Name: Observer_Name.clone(),

				PID,

				Generation,
			});

			Observer_Inner.Changed.notify_waiters();
		} else {
			let Probe_Inner = Arc::clone(&Observer_Inner);

			let Probe_Specification = Observer_Specification.clone();

			let Probe_Cancel = Observer_Cancel.clone();

			let Probe_Sink = Observer_Sink.clone();

			tokio::spawn(async move {
				Probe_Readiness(
					Probe_Inner,
					Probe_Specification,
					Probe_Cancel,
					Probe_Sink,
					PID,
					Generation,
				)
				.await;
			});
		}
	};

	let Result = Run::Await_Observed(&Command, &Cancel, &Observer).await;

	drop(Command);

	if let Some(Pump) = Stdout_Pump {
		let _ = Pump.await;
	}

	if let Some(Pump) = Stderr_Pump {
		let _ = Pump.await;
	}

	let Now = tokio::time::Instant::now();

	let mut Spawn_Failure: Option<Start_Error> = None;

	match Result {
		Ok(Outcome) => {
			let (PID, Phase_Before, Readiness_Before) = {
				let State = Lock(&Inner.State);

				(State.PID, State.Phase, State.Readiness)
			};

			let Facts = Exit_Facts {
				PID: PID.unwrap_or(0),

				Status: Outcome.Status,

				ExitCode: Outcome.ExitCode,

				Success: Outcome.Success,

				Elapsed: Outcome.Elapsed,
			};

			if let Some(PID) = PID {
				let _ = Registry::Release_PID::Fn(&Name, PID);
			}

			let Stopped_Requested = matches!(Phase_Before, Phase::Stopping);

			let Readiness_Failed =
				matches!(Readiness_Before, Readiness_State::Failed);

			if Readiness_Failed {
				let _ = Lock(&Inner.State).Note_Stopped(Some(Facts));

				(Actor_Sink)(Supervisor_Event::Stopped {
					Name: Name.clone(),

					PID,

					Generation,
				});
			} else if Stopped_Requested {
				let _ = Lock(&Inner.State).Note_Stopped(Some(Facts));

				(Actor_Sink)(Supervisor_Event::Stopped {
					Name: Name.clone(),

					PID,

					Generation,
				});
			} else {
				(Actor_Sink)(Supervisor_Event::Exited {
					Name: Name.clone(),

					PID: PID.unwrap_or(0),

					Generation,

					Status: Outcome.Status,

					ExitCode: Outcome.ExitCode,

					Success: Outcome.Success,

					Elapsed: Outcome.Elapsed,
				});

				let Decision = {
					let mut State = Lock(&Inner.State);

					if matches!(State.Phase, Phase::Stopping)
						|| matches!(State.Readiness, Readiness_State::Failed)
					{
						State.Note_Stopped(Some(Facts));

						None
					} else {
						State.Clear_Child(Facts);

						Some(State.Decide_Restart(Now))
					}
				};

				match Decision {
					Some(Restart_Decision::Restart_After {
						Delay,
						Attempt,
					}) => {
						(Actor_Sink)(Supervisor_Event::Restart_Scheduled {
							Name: Name.clone(),

							Attempt,

							Delay,
						});
					},

					Some(Restart_Decision::Do_Not_Restart { Reason }) => {
						(Actor_Sink)(Supervisor_Event::Restart_Refused {
							Name: Name.clone(),

							Reason,
						});
					},

					None => {
						(Actor_Sink)(Supervisor_Event::Stopped {
							Name: Name.clone(),

							PID,

							Generation,
						});
					},
				}
			}
		},

		Err(Error) => {
			let (PID, Reported_Failure) = {
				let State = Lock(&Inner.State);

				let PID = State.PID;

				let Reported_Failure = if Lock(&Spawn_Slot).is_some() {
					let (Program, Message) = match &Error {
						Process_Error::Spawn { Program, Message } => {
							(Program.clone(), Message.clone())
						},

						Process_Error::Wait { Message } => {
							(
								Specification
									.Command
									.Program
									.display()
									.to_string(),
								Message.clone(),
							)
						},

						Process_Error::Runtime { Message } => {
							(
								Specification
									.Command
									.Program
									.display()
									.to_string(),
								Message.clone(),
							)
						},
					};

					Some(Start_Error::Spawn { Program, Message })
				} else {
					None
				};

				(PID, Reported_Failure)
			};

			Spawn_Failure = Reported_Failure;

			if let Some(PID) = PID {
				let _ = Registry::Release_PID::Fn(&Name, PID);
			}

			{
				let mut State = Lock(&Inner.State);

				State.PID = None;

				State.Phase = Phase::Failed;

				State.Last_Error = Some(Error.to_string());

				State.Restart_In_Progress = false;
			}

			(Actor_Sink)(Supervisor_Event::Failed {
				Name: Name.clone(),

				PID,

				Generation,

				Message: Error.to_string(),
			});
		},
	}

	{
		let mut Active = Lock(&Inner.Active);

		if Active.as_ref().map(|Attempt| Attempt.Generation) == Some(Generation)
		{
			*Active = None;
		}
	}

	Inner.Changed.notify_waiters();

	// Answer a failed `Start` only after the state has settled to `Failed`,
	// the active slot is released and waiters were notified, so an immediate
	// retry can never observe the dead attempt as still `Starting`.
	if let Some(Spawn_Error) = Spawn_Failure {
		if let Some(Sender) = Lock(&Spawn_Slot).take() {
			let _ = Sender.send(Err(Spawn_Error));
		}
	}
}

/// Reads one streamed pipe into correlated log records until EOF.
async fn Pump_Logs(
	mut Receiver: mpsc::Receiver<Vec<u8>>,

	Stream: Log_Stream,

	Sink: Event_Sink,

	Name: String,

	Correlation: String,

	Generation: u32,

	Sequence: Arc<AtomicU64>,

	PID_Slot: Arc<AtomicU32>,
) {
	let mut Pending = Vec::new();

	while let Some(Chunk) = Receiver.recv().await {
		for Line in Push_Log_Chunk(&mut Pending, &Chunk, MAX_LOG_LINE) {
			Emit_Log(
				&Sink,
				&Name,
				&Correlation,
				&PID_Slot,
				Generation,
				Stream,
				&Sequence,
				Line,
			);
		}
	}

	if let Some(Line) = Flush_Log_Pending(&mut Pending) {
		Emit_Log(
			&Sink,
			&Name,
			&Correlation,
			&PID_Slot,
			Generation,
			Stream,
			&Sequence,
			Line,
		);
	}
}

/// Emits one correlated log record with the next per-attempt sequence.
fn Emit_Log(
	Sink: &Event_Sink,

	Name: &str,

	Correlation: &str,

	PID_Slot: &AtomicU32,

	Generation: u32,

	Stream: Log_Stream,

	Sequence: &AtomicU64,

	Line: String,
) {
	let Next = Sequence.fetch_add(1, Ordering::Relaxed).saturating_add(1);

	Sink(Supervisor_Event::Log(Log_Record {
		Name: Name.to_string(),

		Correlation: Correlation.to_string(),

		PID: PID_Slot.load(Ordering::Relaxed),

		Generation,

		Stream,

		Sequence: Next,

		Line,
	}));
}

/// Polls the declarative readiness probe until ready, cancelled or expired.
async fn Probe_Readiness(
	Inner: Arc<Supervisor_Inner>,

	Specification: ChildSpecification,

	Cancel: Cancellation,

	Sink: Event_Sink,

	PID: u32,

	Generation: u32,
) {
	let Probe = Specification.Readiness.clone();

	let Timeout = Probe.Timeout();

	let Interval = Probe.Interval();

	let Deadline = tokio::time::Instant::now() + Timeout;

	let mut Last_Error = String::from("no response");

	loop {
		if Cancel.Is_Cancelled() {
			return;
		}

		{
			let State = Lock(&Inner.State);

			if State.Generation != Generation || State.Phase != Phase::Starting
			{
				return;
			}
		}

		match Probe.Check().await {
			Ok(()) => {
				let Now = tokio::time::Instant::now();

				let Accepted = {
					let mut State = Lock(&Inner.State);

					if State.Generation == Generation
						&& State.Phase == Phase::Starting
					{
						State.Note_Ready(Now)
					} else {
						false
					}
				};

				if Accepted {
					Sink(Supervisor_Event::Ready {
						Name: Specification.Name.clone(),

						PID,

						Generation,
					});

					Inner.Changed.notify_waiters();
				}

				return;
			},

			Err(Message) => {
				Last_Error = Message;
			},
		}

		if tokio::time::Instant::now() >= Deadline {
			let Failed = {
				let mut State = Lock(&Inner.State);

				State.Note_Readiness_Failed(Last_Error.clone())
			};

			if Failed {
				Sink(Supervisor_Event::Readiness_Failed {
					Name: Specification.Name.clone(),

					PID,

					Generation,

					Timeout,

					Last_Error: Last_Error.clone(),
				});

				let _ = Registry::Release_PID::Fn(&Specification.Name, PID);

				Cancel.Cancel();

				Inner.Changed.notify_waiters();
			}

			return;
		}

		tokio::select! {
			_ = Cancel.Wait() => return,

			_ = tokio::time::sleep(Interval.max(Duration::from_millis(1))) => {},
		}
	}
}

#[cfg(test)]
mod Test {
	use std::sync::Mutex as Standard_Mutex;

	use super::*;

	fn Collecting_Sink(
		Events: &Arc<Standard_Mutex<Vec<Supervisor_Event>>>,
	) -> Event_Sink {
		let Events = Arc::clone(Events);

		Arc::new(move |Event| {
			Events
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner())
				.push(Event);
		})
	}

	fn Echo_Command(Text: &str) -> crate::Process::Specification {
		#[cfg(windows)]
		{
			crate::Process::Specification::New("cmd")
				.With_Arguments(["/C", &format!("echo {Text}")])
		}

		#[cfg(not(windows))]
		{
			crate::Process::Specification::New("sh")
				.With_Arguments(["-c", &format!("echo {Text}")])
		}
	}

	#[tokio::test]
	async fn Stream_Correlated_Logs_And_Settle_Natural_Exit() {
		let Events = Arc::new(Standard_Mutex::new(Vec::new()));

		let Specification = ChildSpecification::New(
			"supervisor-test-echo",
			Echo_Command("hello-supervisor"),
		)
		.With_Event_Sink(Collecting_Sink(&Events));

		let Handle = Start(Specification).await.expect("echo spawns");

		Handle.Wait_Stopped().await;

		let Recorded = Events
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.clone();

		let Spawned = Recorded
			.iter()
			.find_map(|Event| {
				match Event {
					Supervisor_Event::Spawned {
						Name,
						PID,
						Generation,
						Correlation,
						..
					} => {
						Some((
							Name.clone(),
							*PID,
							*Generation,
							Correlation.clone(),
						))
					},

					_ => None,
				}
			})
			.expect("spawn event");

		assert_eq!(Spawned.0, "supervisor-test-echo");

		assert_eq!(Spawned.2, 1);

		assert_eq!(Spawned.3, "supervisor-test-echo#g1");

		let Logs: Vec<Log_Record> = Recorded
			.iter()
			.filter_map(|Event| {
				match Event {
					Supervisor_Event::Log(Record) => Some(Record.clone()),

					_ => None,
				}
			})
			.collect();

		assert!(Logs.iter().any(|Record| {
			Record.Line.contains("hello-supervisor")
				&& Record.Correlation == "supervisor-test-echo#g1"
		}));

		assert!(Recorded.iter().any(|Event| {
			matches!(Event, Supervisor_Event::Exited { ExitCode: Some(0), .. })
		}));

		let Snapshot = Handle.Snapshot();

		assert_eq!(Snapshot.Phase, Phase::Stopped);

		assert_eq!(Snapshot.PID, None);

		assert!(Snapshot.Last_Exit.is_some());

		assert!(!Is_Running("supervisor-test-echo"));
	}

	#[tokio::test]
	async fn Stop_Terminates_Long_Running_Child() {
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

	#[tokio::test]
	async fn Terminate_Child_On_Readiness_Failure() {
		#[cfg(windows)]
		let Command = crate::Process::Specification::New("cmd")
			.With_Arguments(["/C", "ping -n 30 127.0.0.1 > nul"]);

		#[cfg(not(windows))]
		let Command = crate::Process::Specification::New("sh")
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

		let Failure = Handle
			.Wait_Ready()
			.await
			.expect_err("closed port never becomes ready");

		assert_eq!(Failure.Timeout, Duration::from_millis(150));

		Handle.Wait_Stopped().await;

		let Snapshot = Handle.Snapshot();

		assert_eq!(Snapshot.Phase, Phase::Failed);

		assert_eq!(Snapshot.PID, None);

		assert_eq!(Snapshot.Readiness, Readiness_State::Failed);
	}

	#[tokio::test]
	async fn Adopt_Active_Name_And_Refuse_Stopping_Name() {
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

	#[tokio::test]
	async fn Settle_Spawn_Failure_Before_Start_Returns_Error() {
		let Specification = ChildSpecification::New(
			"supervisor-test-spawn-failure",
			crate::Process::Specification::New(
				"definitely-not-a-real-supervisor-test-program",
			),
		);

		let Started = Start(Specification).await;

		assert!(matches!(Started, Err(Start_Error::Spawn { .. })));

		let Snapshot = Snapshot("supervisor-test-spawn-failure")
			.expect("failed name stays in the table");

		assert_eq!(Snapshot.Phase, Phase::Failed);

		assert_eq!(Snapshot.PID, None);

		assert!(Snapshot.Last_Error.is_some());

		assert!(!Is_Running("supervisor-test-spawn-failure"));
	}

	#[tokio::test]
	async fn Refuse_Restart_Worker_After_Deliberate_Stop() {
		let Name = "supervisor-test-stopped-in-progress";

		let Inner = Entry(Name);

		{
			let mut State = Lock(&Inner.State);

			State.Phase = Phase::Backing_Off;

			State.Restart_Suppressed = true;

			State.Restart_In_Progress = true;
		}

		let Started =
			Start(ChildSpecification::New(Name, Echo_Command("never-spawned")))
				.await;

		assert!(matches!(Started, Err(Start_Error::Stopping { .. })));

		let Snapshot = Snapshot(Name).expect("refused name stays in the table");

		assert_eq!(Snapshot.Generation, 0);

		assert_eq!(Snapshot.Phase, Phase::Backing_Off);

		assert_eq!(Snapshot.PID, None);
	}

	/// Contract law rows: closed Carrier families consumed by the supervisor
	/// runtime tests.
	#[test]
	fn Emit_Held_Law_Rows_For_Closed_Supervisor_Families() {
		assert!(Carrier::Assert_Contract_Coverage().Validate().is_ok());
	}
}

use std::{
	sync::{
		Arc,
		LazyLock,
		Mutex,
		MutexGuard,
		atomic::{AtomicU32, AtomicU64, Ordering},
	},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;
use tokio::sync::{Notify, mpsc, oneshot};

use super::{
	ChildSpecification,
	Event_Sink,
	Exit_Facts,
	Flush_Log_Pending,
	Log_Record,
	Log_Stream,
	Phase,
	Push_Log_Chunk,
	Readiness_Failure,
	Readiness_Probe,
	Readiness_State,
	Restart_Begin,
	Restart_Decision,
	Stop_Effect,
	Supervisor_Event,
	Supervisor_Snapshot,
	Supervisor_State,
};
use crate::{
	Platform::Process::{
		Native::Terminate_Tree::Fn as Terminate_Tree,
		Ownership::{Lease::Struct as Lease, Registry},
	},
	Process::{Cancellation, Error as Process_Error, Output, Run},
};
