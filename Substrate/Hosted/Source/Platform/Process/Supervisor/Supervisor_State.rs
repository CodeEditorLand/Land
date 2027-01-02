//! # Hosted::Platform::Process::Supervisor::Supervisor_State::Supervisor_State: pure lifecycle, restart and readiness state machine
//!
//! ## Contract
//!
//! - `Phase::{Idle, Starting, Ready, Backing_Off, Stopping, Stopped, Failed}`:
//!   one child generation's lifecycle. `Is_Active()` is true for `Starting`,
//!   `Ready` and `Stopping`; `Is_Running()` additionally requires a known PID
//!   and covers the same three phases (a stop request keeps the child
//!   observable until it settles).
//! - `Supervisor_State::New(Name)`: an idle budget with no child, zero restart
//!   attempts and no suppression or force flags.
//! - `Begin_Attempt(&mut self, Specification, Now)`: starts one generation:
//!   bumps `Generation`, records `Started_At`, resets PID/readiness/exit view
//!   and installs the specification's restart policy, shutdown order, stop
//!   grace (`max(Lease_Grace, Command.Kill_Grace)`) and readiness timeout. It
//!   deliberately keeps `Restart_Suppressed` and `Restart_In_Progress` so a
//!   shutdown begun while a launch is in flight stays suppressed and two
//!   restart workers cannot overlap.
//! - `Note_Spawned(PID, Now)`: records the PID, clears `Restart_In_Progress`
//!   and the one-shot `Force_Restart`, resets the restart budget when the
//!   policy says `Reset_On_Start`, and settles `Ready` immediately for
//!   `Immediate` readiness.
//! - `Note_Ready(Now) -> bool` / `Note_Readiness_Failed(Error) -> bool`: only a
//!   still-`Starting` generation transitions; stale probe completions are
//!   ignored.
//! - `Request_Stop() -> Stop_Effect`: `Starting`/`Ready`/`Stopping` become
//!   `Stopping`, mark the stop deliberate (`Restart_Suppressed`, clearing the
//!   one-shot force) and ask the runtime to cancel the child; `Backing_Off`
//!   becomes `Stopped` with the same suppression so a queued restart worker
//!   refuses to respawn; terminal phases are a no-op. An explicit relaunch
//!   clears suppression through `Allow_Restart`.
//! - `Clear_Child(Facts)`: drops the PID and records the exit facts.
//! - `Decide_Restart(Now) -> Restart_Decision`: consumes the one-shot force
//!   flag, refuses on suppression or `Restart_Policy::Never`, resets the budget
//!   after a quiet `Quiet_Window` or a forced reload, schedules the exponential
//!   backoff when below `Maximum_Attempts` (or forced), and otherwise refuses
//!   as `Exhausted`. Scheduling moves to `Backing_Off`; refusal moves to
//!   `Stopped`.
//! - `Note_Stopped(Option<Facts>)`: settles `Stopped`, or `Failed` when the
//!   readiness probe had already failed.
//! - `Allow_Restart()` resets the budget and clears suppression and force;
//!   `Suppress_Restart()` sets suppression and clears force;
//!   `Prepare_Reload_Restart()` clears suppression and arms one forced restart;
//!   `Cancel_Reload_Restart()` clears only force;
//!   `Schedule_Reload_Restart(Delay, Now)` clears suppression and force,
//!   increments the budget, records the restart time, moves to `Backing_Off`
//!   and returns `Restart_After`.
//! - `Begin_Restart() -> Restart_Begin`: atomic guard for a restart worker;
//!   `End_Restart(Success)` clears the in-progress flag and resets the budget
//!   on success.
//! - `Snapshot() -> Supervisor_Snapshot`: cloneable typed view of every field.
//!
//! ## Limits
//!
//! - Pure state only: no OS calls, no locks, no timers. `tokio::time::Instant`
//!   is the monotonic clock value supplied by callers and tests.

/// One generation's lifecycle phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
	/// No child has been started yet.
	Idle,

	/// Spawned or awaiting readiness.
	Starting,

	/// Running and ready.
	Ready,

	/// Exited and waiting for the caller to respawn after the backoff delay.
	Backing_Off,

	/// A stop request cancelled the active child; settlement is pending.
	Stopping,

	/// The child settled and no restart is pending.
	Stopped,

	/// The child failed to start, failed readiness or the runner failed.
	Failed,
}

impl Phase {
	/// Whether an active child attempt exists (including one being stopped).
	pub fn Is_Active(&self) -> bool {
		matches!(self, Self::Starting | Self::Ready | Self::Stopping)
	}

	/// Stable label for diagnostics and tests.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Idle => "Idle",

			Self::Starting => "Starting",

			Self::Ready => "Ready",

			Self::Backing_Off => "BackingOff",

			Self::Stopping => "Stopping",

			Self::Stopped => "Stopped",

			Self::Failed => "Failed",
		}
	}
}

/// Readiness outcome of the current generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness_State {
	/// The probe has not succeeded or failed yet.
	Pending,

	/// Readiness is satisfied.
	Ready,

	/// The probe budget expired.
	Failed,
}

/// Settled facts of one ended generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exit_Facts {
	/// Direct child PID that ended.
	pub PID: u32,

	/// How the runner settled.
	pub Status: crate::Process::Status::Status,

	/// Real exit code when one exists.
	pub ExitCode: Option<i32>,

	/// Whether the child exited normally with code 0.
	pub Success: bool,

	/// Wall time from before spawn until settlement.
	pub Elapsed: Duration,
}

/// Cloneable typed view of one named supervisor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supervisor_Snapshot {
	/// Stable child identity.
	pub Name: String,

	/// Current lifecycle phase.
	pub Phase: Phase,

	/// Direct child PID while running, `None` otherwise.
	pub PID: Option<u32>,

	/// Monotonic spawn generation.
	pub Generation: u32,

	/// Correlation key `<Name>#g<Generation>`.
	pub Correlation: String,

	/// When the current generation started.
	pub Started_At: Option<tokio::time::Instant>,

	/// When readiness was satisfied.
	pub Ready_At: Option<tokio::time::Instant>,

	/// Restart budget count.
	pub Restart_Attempts: u32,

	/// When the last restart was scheduled or recorded.
	pub Last_Restart: Option<tokio::time::Instant>,

	/// Deliberate stop suppression flag.
	pub Restart_Suppressed: bool,

	/// One-shot forced reload restart flag.
	pub Force_Restart: bool,

	/// Whether a restart worker is currently launching.
	pub Restart_In_Progress: bool,

	/// Readiness state of the current generation.
	pub Readiness: Readiness_State,

	/// Last readiness or runner failure text.
	pub Last_Error: Option<String>,

	/// Configured readiness budget of the current generation.
	pub Readiness_Timeout: Duration,

	/// Settled facts of the last ended generation.
	pub Last_Exit: Option<Exit_Facts>,

	/// Shutdown order of the current specification.
	pub Shutdown_Order: u32,
}

/// What the runtime must do for a stop request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop_Effect {
	/// Cancel the active child attempt (with its last known PID).
	Cancel_Child {
		/// Last known direct child PID.
		PID: Option<u32>,
	},

	/// A pending backoff restart was cancelled; no child exists.
	Clear_Backoff,

	/// Nothing active to stop.
	None,
}

/// Mutable state owned by one named supervisor.
#[derive(Clone, Debug)]
pub struct Supervisor_State {
	/// Stable child identity.
	pub Name: String,

	/// Current lifecycle phase.
	pub Phase: Phase,

	/// Direct child PID while running.
	pub PID: Option<u32>,

	/// Monotonic spawn generation.
	pub Generation: u32,

	/// When the current generation started.
	pub Started_At: Option<tokio::time::Instant>,

	/// When readiness was satisfied.
	pub Ready_At: Option<tokio::time::Instant>,

	/// Restart policy installed by the current specification.
	pub Restart: Restart_Policy,

	/// Restart budget count.
	pub Restart_Attempts: u32,

	/// When the last restart was scheduled or recorded.
	pub Last_Restart: Option<tokio::time::Instant>,

	/// Deliberate stop suppression flag.
	pub Restart_Suppressed: bool,

	/// One-shot forced reload restart flag.
	pub Force_Restart: bool,

	/// Whether a restart worker is currently launching.
	pub Restart_In_Progress: bool,

	/// Readiness state of the current generation.
	pub Readiness: Readiness_State,

	/// Last readiness or runner failure text.
	pub Last_Error: Option<String>,

	/// Configured readiness budget of the current generation.
	pub Readiness_Timeout: Duration,

	/// Settled facts of the last ended generation.
	pub Last_Exit: Option<Exit_Facts>,

	/// Shutdown order of the current specification.
	pub Shutdown_Order: u32,

	/// Grace used by the stop fallback.
	pub Stop_Grace: Duration,
}

impl Supervisor_State {
	/// An idle supervisor state for `Name`.
	pub fn New(Name: &str) -> Self {
		Self {
			Name: Name.to_string(),

			Phase: Phase::Idle,

			PID: None,

			Generation: 0,

			Started_At: None,

			Ready_At: None,

			Restart: Restart_Policy::Never,

			Restart_Attempts: 0,

			Last_Restart: None,

			Restart_Suppressed: false,

			Force_Restart: false,

			Restart_In_Progress: false,

			Readiness: Readiness_State::Pending,

			Last_Error: None,

			Readiness_Timeout: Duration::ZERO,

			Last_Exit: None,

			Shutdown_Order: 0,

			Stop_Grace: Duration::from_millis(500),
		}
	}

	/// Correlation key for the current generation.
	pub fn Correlation(&self) -> String {
		format!("{}#g{}", self.Name, self.Generation)
	}

	/// Cloneable typed snapshot of every field.
	pub fn Snapshot(&self) -> Supervisor_Snapshot {
		Supervisor_Snapshot {
			Name: self.Name.clone(),

			Phase: self.Phase,

			PID: self.PID,

			Generation: self.Generation,

			Correlation: self.Correlation(),

			Started_At: self.Started_At,

			Ready_At: self.Ready_At,

			Restart_Attempts: self.Restart_Attempts,

			Last_Restart: self.Last_Restart,

			Restart_Suppressed: self.Restart_Suppressed,

			Force_Restart: self.Force_Restart,

			Restart_In_Progress: self.Restart_In_Progress,

			Readiness: self.Readiness,

			Last_Error: self.Last_Error.clone(),

			Readiness_Timeout: self.Readiness_Timeout,

			Last_Exit: self.Last_Exit.clone(),

			Shutdown_Order: self.Shutdown_Order,
		}
	}

	/// Whether a child is currently observable (including one being stopped).
	pub fn Is_Running(&self) -> bool {
		self.PID.is_some() && self.Phase.Is_Active()
	}

	/// Whether a stop request has an active child to cancel.
	pub fn Has_Active_Child(&self) -> bool {
		matches!(self.Phase, Phase::Starting | Phase::Ready)
	}

	/// Starts one generation from `Specification`.
	pub fn Begin_Attempt(
		&mut self,

		Specification: &ChildSpecification,

		Now: tokio::time::Instant,
	) {
		self.Generation = self.Generation.saturating_add(1);

		self.Phase = Phase::Starting;

		self.PID = None;

		self.Started_At = Some(Now);

		self.Ready_At = None;

		self.Restart = Specification.Restart;

		self.Shutdown_Order = Specification.Shutdown_Order;

		self.Stop_Grace =
			Specification.Lease_Grace.max(Specification.Command.KillGrace);

		self.Readiness = Readiness_State::Pending;

		self.Last_Error = None;

		self.Readiness_Timeout = Specification.Readiness.Timeout();
	}

	/// Records a successful spawn and settles immediate readiness when
	/// `Immediate` is true.
	pub fn Note_Spawned(
		&mut self,

		PID: u32,

		Immediate: bool,

		Now: tokio::time::Instant,
	) {
		self.PID = Some(PID);

		self.Restart_In_Progress = false;

		self.Force_Restart = false;

		if let Restart_Policy::Backoff { Reset_On_Start: true, .. } =
			self.Restart
		{
			self.Restart_Attempts = 0;
		}

		if Immediate && self.Phase == Phase::Starting {
			self.Readiness = Readiness_State::Ready;

			self.Ready_At = Some(Now);

			self.Phase = Phase::Ready;
		}
	}

	/// Marks the current generation ready; stale generations return false.
	pub fn Note_Ready(&mut self, Now: tokio::time::Instant) -> bool {
		if self.Phase != Phase::Starting {
			return false;
		}

		self.Readiness = Readiness_State::Ready;

		self.Ready_At = Some(Now);

		self.Phase = Phase::Ready;

		true
	}

	/// Marks readiness failed for a still-starting generation.
	pub fn Note_Readiness_Failed(&mut self, Error: String) -> bool {
		if self.Phase != Phase::Starting {
			return false;
		}

		self.Readiness = Readiness_State::Failed;

		self.Last_Error = Some(Error);

		self.Phase = Phase::Stopping;

		true
	}

	/// Applies a stop request and reports what the runtime must do.
	pub(crate) fn Request_Stop(&mut self) -> Stop_Effect {
		match self.Phase {
			Phase::Starting | Phase::Ready | Phase::Stopping => {
				self.Phase = Phase::Stopping;

				self.Restart_Suppressed = true;

				self.Force_Restart = false;

				Stop_Effect::Cancel_Child { PID: self.PID }
			},

			Phase::Backing_Off => {
				self.Phase = Phase::Stopped;

				self.PID = None;

				self.Restart_Suppressed = true;

				self.Force_Restart = false;

				Stop_Effect::Clear_Backoff
			},

			Phase::Idle | Phase::Stopped | Phase::Failed => Stop_Effect::None,
		}
	}

	/// Drops the PID and records the exit facts.
	pub fn Clear_Child(&mut self, Facts: Exit_Facts) {
		self.PID = None;

		self.Last_Exit = Some(Facts);
	}

	/// Settles a stop or readiness failure.
	pub fn Note_Stopped(&mut self, Facts: Option<Exit_Facts>) {
		self.PID = None;

		if let Some(Facts) = Facts {
			self.Last_Exit = Some(Facts);
		}

		self.Phase = if self.Readiness == Readiness_State::Failed {
			Phase::Failed
		} else {
			Phase::Stopped
		};
	}

	/// Decides whether and when to restart after a natural exit.
	pub fn Decide_Restart(
		&mut self,

		Now: tokio::time::Instant,
	) -> Restart_Decision {
		let Force = self.Force_Restart;

		self.Force_Restart = false;

		if self.Restart_Suppressed {
			self.Phase = Phase::Stopped;

			return Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Suppressed,
			};
		}

		let (Initial, Maximum, Maximum_Attempts, Quiet_Window) =
			match self.Restart {
				Restart_Policy::Never => {
					self.Phase = Phase::Stopped;

					return Restart_Decision::Do_Not_Restart {
						Reason: Restart_Refusal::Policy_Never,
					};
				},

				Restart_Policy::Backoff {
					Initial,

					Maximum,

					Maximum_Attempts,

					Quiet_Window,
					..
				} => (Initial, Maximum, Maximum_Attempts, Quiet_Window),
			};

		if let Some(Last) = self.Last_Restart {
			if Now.saturating_duration_since(Last) >= Quiet_Window {
				self.Restart_Attempts = 0;
			}
		}

		if Force {
			self.Restart_Attempts = 0;
		}

		let Previous = self.Restart_Attempts;

		if Previous < Maximum_Attempts || Force {
			self.Restart_Attempts = Previous.saturating_add(1);

			self.Last_Restart = Some(Now);

			let Delay =
				crate::Backoff::Exponential::Fn(Previous, Initial, Maximum);

			self.Phase = Phase::Backing_Off;

			Restart_Decision::Restart_After {
				Delay,

				Attempt: self.Restart_Attempts,
			}
		} else {
			self.Phase = Phase::Stopped;

			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Exhausted,
			}
		}
	}

	/// Re-enables automatic restarts and resets the budget.
	pub fn Allow_Restart(&mut self) {
		self.Restart_Attempts = 0;

		self.Restart_Suppressed = false;

		self.Force_Restart = false;
	}

	/// Marks the next exit as deliberate and drops a pending forced reload.
	pub fn Suppress_Restart(&mut self) {
		self.Restart_Suppressed = true;

		self.Force_Restart = false;
	}

	/// Clears suppression and arms one budget-bypassing reload restart.
	pub fn Prepare_Reload_Restart(&mut self) {
		self.Restart_Suppressed = false;

		self.Force_Restart = true;
	}

	/// Drops a failed reload's one-shot force request.
	pub fn Cancel_Reload_Restart(&mut self) { self.Force_Restart = false; }

	/// Queues a reload respawn after a timeout hard-kill.
	pub fn Schedule_Reload_Restart(
		&mut self,

		Delay: Duration,

		Now: tokio::time::Instant,
	) -> Restart_Decision {
		self.Restart_Suppressed = false;

		self.Force_Restart = false;

		self.Restart_Attempts = self.Restart_Attempts.saturating_add(1);

		self.Last_Restart = Some(Now);

		self.Phase = Phase::Backing_Off;

		Restart_Decision::Restart_After {
			Delay,

			Attempt: self.Restart_Attempts,
		}
	}

	/// Atomically asks to begin a respawn; see `Restart_Begin`.
	pub fn Begin_Restart(&mut self) -> Restart_Begin {
		if self.Restart_Suppressed {
			return Restart_Begin::Suppressed;
		}

		if self.Has_Active_Child() {
			return Restart_Begin::Running;
		}

		if self.Restart_In_Progress {
			return Restart_Begin::In_Progress;
		}

		self.Restart_In_Progress = true;

		Restart_Begin::Started
	}

	/// Finishes a respawn attempt started with `Begin_Restart`.
	pub fn End_Restart(&mut self, Success: bool) {
		if Success {
			self.Restart_Attempts = 0;
		}

		self.Restart_In_Progress = false;
	}
}

#[cfg(test)]
mod Test {
	use std::time::Duration;

	use super::*;

	fn State() -> Supervisor_State { Supervisor_State::New("child") }

	fn Now_At(Millis: u64) -> tokio::time::Instant {
		tokio::time::Instant::now() + Duration::from_millis(Millis)
	}

	fn Facts(PID: u32) -> Exit_Facts {
		Exit_Facts {
			PID,

			Status: crate::Process::Status::Status::Exited,

			ExitCode: Some(1),

			Success: false,

			Elapsed: Duration::from_millis(5),
		}
	}

	fn Backoff(Attempts: u32, Reset_On_Start: bool) -> Restart_Policy {
		Restart_Policy::Backoff {
			Initial: Duration::from_millis(1_000),

			Maximum: Duration::from_millis(16_000),

			Maximum_Attempts: Attempts,

			Quiet_Window: Duration::from_secs(300),

			Reset_On_Start,
		}
	}

	#[test]
	fn Double_Backoff_And_Exhaust_Restart_Budget() {
		let mut State = State();

		State.Restart = Backoff(5, false);

		let mut Delays = Vec::new();

		for Index in 0..5 {
			let Decision = State.Decide_Restart(Now_At(Index));

			match Decision {
				Restart_Decision::Restart_After { Delay, Attempt } => {
					assert_eq!(u64::from(Attempt), Index + 1);

					Delays.push(Delay.as_millis());
				},

				Other => panic!("expected restart, got {Other:?}"),
			}
		}

		assert_eq!(Delays, vec![1_000, 2_000, 4_000, 8_000, 16_000]);

		assert_eq!(
			State.Decide_Restart(Now_At(10)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Exhausted
			}
		);

		assert_eq!(State.Phase, Phase::Stopped);
	}

	#[test]
	fn Reset_Budget_On_Quiet_Window_And_Consume_Force_Once() {
		let mut State = State();

		State.Restart = Backoff(1, false);

		assert!(matches!(
			State.Decide_Restart(Now_At(0)),
			Restart_Decision::Restart_After { .. }
		));

		assert!(matches!(
			State.Decide_Restart(Now_At(1)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Exhausted
			}
		));

		State.Prepare_Reload_Restart();

		match State.Decide_Restart(Now_At(2)) {
			Restart_Decision::Restart_After { Delay, Attempt } => {
				assert_eq!(Delay, Duration::from_millis(1_000));

				assert_eq!(Attempt, 1);
			},

			Other => panic!("expected forced restart, got {Other:?}"),
		}

		assert!(!State.Force_Restart);

		assert!(matches!(
			State.Decide_Restart(Now_At(3)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Exhausted
			}
		));

		// A quiet window longer than 300 s resets the budget again.
		assert!(matches!(
			State.Decide_Restart(Now_At(300_003)),
			Restart_Decision::Restart_After { .. }
		));
	}

	#[test]
	fn Refuse_Restart_When_Suppressed_And_Consume_Force() {
		let mut State = State();

		State.Restart = Backoff(5, false);

		State.Prepare_Reload_Restart();

		State.Suppress_Restart();

		assert_eq!(
			State.Decide_Restart(Now_At(0)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Suppressed
			}
		);

		assert!(!State.Force_Restart);

		assert_eq!(State.Phase, Phase::Stopped);
	}

	#[test]
	fn Refuse_Restart_Under_Never_Policy() {
		let mut State = State();

		assert_eq!(
			State.Decide_Restart(Now_At(0)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Policy_Never
			}
		);
	}

	#[test]
	fn Reject_Stale_Probes_On_Spawn_And_Ready_Transitions() {
		let mut Deferred = State();

		let Start = Now_At(0);

		Deferred.Restart = Backoff(5, true);

		Deferred.Restart_Attempts = 3;

		Deferred.Restart_In_Progress = true;

		Deferred.Phase = Phase::Starting;

		Deferred.Note_Spawned(4242, false, Start);

		assert_eq!(Deferred.PID, Some(4242));

		assert_eq!(Deferred.Restart_Attempts, 0);

		assert!(!Deferred.Restart_In_Progress);

		assert_eq!(Deferred.Phase, Phase::Starting);

		let mut Immediate = State();

		Immediate.Phase = Phase::Starting;

		Immediate.Note_Spawned(4243, true, Start);

		assert_eq!(Immediate.Phase, Phase::Ready);

		assert_eq!(Immediate.Readiness, Readiness_State::Ready);

		assert_eq!(Immediate.Ready_At, Some(Start));

		assert!(Deferred.Note_Ready(Start));

		assert_eq!(Deferred.Phase, Phase::Ready);

		assert!(!Deferred.Note_Ready(Start));

		assert!(!Deferred.Note_Readiness_Failed(String::from("late")));

		assert_eq!(Deferred.Readiness, Readiness_State::Ready);
	}

	#[test]
	fn Settle_Failed_On_Readiness_Failure_And_Cancel_Child_On_Stop() {
		let mut State = State();

		State.Phase = Phase::Starting;

		State.PID = Some(77);

		State.Readiness_Timeout = Duration::from_secs(60);

		assert!(State.Note_Readiness_Failed(String::from("status 503")));

		assert_eq!(
			State.Request_Stop(),
			Stop_Effect::Cancel_Child { PID: Some(77) }
		);

		State.Note_Stopped(Some(Facts(77)));

		assert_eq!(State.Phase, Phase::Failed);

		assert_eq!(State.PID, None);

		assert_eq!(State.Last_Error, Some(String::from("status 503")));
	}

	#[test]
	fn Cancel_Pending_Backoff_On_Stop_And_Ignore_Idle_Stop() {
		let mut State = State();

		assert_eq!(State.Request_Stop(), Stop_Effect::None);

		State.Restart = Backoff(5, false);

		State.Phase = Phase::Backing_Off;

		State.Force_Restart = true;

		assert_eq!(State.Request_Stop(), Stop_Effect::Clear_Backoff);

		assert_eq!(State.Phase, Phase::Stopped);

		assert!(State.Restart_Suppressed);

		assert!(!State.Force_Restart);

		// A restart worker that was already sleeping wakes after the stop and
		// asks to begin a respawn: the deliberate stop refuses it.
		assert_eq!(State.Begin_Restart(), Restart_Begin::Suppressed);

		assert_eq!(
			State.Decide_Restart(Now_At(1)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Suppressed
			}
		);

		assert_eq!(State.Request_Stop(), Stop_Effect::None);

		State.Allow_Restart();

		assert!(!State.Restart_Suppressed);

		assert_eq!(State.Begin_Restart(), Restart_Begin::Started);
	}

	#[test]
	fn Suppress_Automatic_Restart_After_Stop_On_Running_Child() {
		let mut State = State();

		State.Restart = Backoff(5, false);

		State.Phase = Phase::Ready;

		State.PID = Some(31);

		State.Prepare_Reload_Restart();

		assert_eq!(
			State.Request_Stop(),
			Stop_Effect::Cancel_Child { PID: Some(31) }
		);

		assert_eq!(State.Phase, Phase::Stopping);

		assert!(State.Restart_Suppressed);

		assert!(!State.Force_Restart);

		State.Note_Stopped(Some(Facts(31)));

		assert_eq!(State.Phase, Phase::Stopped);

		assert_eq!(
			State.Decide_Restart(Now_At(1)),
			Restart_Decision::Do_Not_Restart {
				Reason: Restart_Refusal::Suppressed
			}
		);
	}

	#[test]
	fn Guard_Restart_Begin_Against_Suppression_Running_And_Overlap() {
		let mut State = State();

		State.Restart_Suppressed = true;

		assert_eq!(State.Begin_Restart(), Restart_Begin::Suppressed);

		State.Restart_Suppressed = false;

		State.Phase = Phase::Ready;

		assert_eq!(State.Begin_Restart(), Restart_Begin::Running);

		State.Phase = Phase::Backing_Off;

		assert_eq!(State.Begin_Restart(), Restart_Begin::Started);

		assert_eq!(State.Begin_Restart(), Restart_Begin::In_Progress);

		State.End_Restart(false);

		assert!(!State.Restart_In_Progress);

		assert_eq!(State.Begin_Restart(), Restart_Begin::Started);
	}

	#[test]
	fn Increment_Budget_On_Reload_Schedule_And_Reset_Flags_On_Allow() {
		let mut State = State();

		State.Restart_Attempts = 2;

		match State.Schedule_Reload_Restart(Duration::from_secs(1), Now_At(0)) {
			Restart_Decision::Restart_After { Delay, Attempt } => {
				assert_eq!(Delay, Duration::from_secs(1));

				assert_eq!(Attempt, 3);
			},

			Other => panic!("expected reload restart, got {Other:?}"),
		}

		assert_eq!(State.Phase, Phase::Backing_Off);

		assert!(!State.Restart_Suppressed);

		assert!(!State.Force_Restart);

		State.Restart_Suppressed = true;

		State.Force_Restart = true;

		State.Allow_Restart();

		assert_eq!(State.Restart_Attempts, 0);

		assert!(!State.Restart_Suppressed);

		assert!(!State.Force_Restart);

		State.Prepare_Reload_Restart();

		assert!(State.Force_Restart);

		State.Cancel_Reload_Restart();

		assert!(!State.Force_Restart);
	}

	#[test]
	fn Report_Correlation_And_Running_State_In_Snapshot() {
		let mut State = State();

		State.Phase = Phase::Ready;

		State.PID = Some(9);

		State.Generation = 4;

		let Snapshot = State.Snapshot();

		assert_eq!(Snapshot.Correlation, "child#g4");

		assert_eq!(Snapshot.Phase, Phase::Ready);

		assert_eq!(Snapshot.PID, Some(9));

		assert!(State.Is_Running());

		State.Phase = Phase::Backing_Off;

		assert!(!State.Is_Running());

		assert_eq!(Phase::Starting.Label(), "Starting");

		assert_eq!(Phase::Backing_Off.Label(), "BackingOff");
	}

	#[test]
	fn Reset_Budget_On_Restart_Success() {
		let mut State = State();

		State.Restart_Attempts = 4;

		State.Restart_In_Progress = true;

		State.End_Restart(true);

		assert_eq!(State.Restart_Attempts, 0);

		assert!(!State.Restart_In_Progress);
	}

	/// Contract law rows: closed Carrier families and coverage monotonicity of
	/// restart budgets.
	#[test]
	fn Emit_Held_Law_Rows_For_Closed_Families_And_Restart_Budget_Coverage() {
		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Coverage_Monotonicity(
			Carrier::ContainerCount::New(1),
			Carrier::ContainerCount::New(2),
			Carrier::ContainerCount::New(4),
			"restart budget coverage is monotone over required restarts",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use std::time::Duration;

use super::{
	Child_Specification::ChildSpecification,
	Restart_Policy::{
		Restart_Begin, Restart_Decision, Restart_Policy, Restart_Refusal,
	},
};
