//! # Backplane::Activation: cues, guards, invocations and receipts
//!
//! ## What this is
//!
//! The pure activation vocabulary: four machines, the states each may occupy,
//! a `Cue` that requests, a `Guard` that decides, an `Activation` that records
//! why a cell is active, an `Invocation` attempt and a `Receipt` that proves
//! the outcome.
//!
//! ## Why it exists
//!
//! Activation is currently a boolean flag inside each Element; an excluded
//! cell, a blocked cell and a reused cell are indistinguishable. One small
//! state machine and one receipt shape make activation explainable and give
//! the build and runtime the same evidence.
//!
//! ## What it refuses
//!
//! - An illegal transition: `Transition` returns the refused edge.
//! - An unexplained activation: every `Activation` carries a `Reason`.
//! - A receipt without an outcome: `Receipt` requires `Outcome`.
//! - A runtime registry: these are plain values, not a global dispatcher.

/// One of the four machines that may activate a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Machine {
	/// The build/expansion machine.
	Build,

	/// The product runtime machine.
	Runtime,

	/// The development/telemetry machine.
	Dev,

	/// The durable recovery machine.
	Recovery,
}

impl Machine {
	/// The machine's name.
	pub fn Name(&self) -> &'static str {
		match self {
			Machine::Build => "build",

			Machine::Runtime => "runtime",

			Machine::Dev => "dev",

			Machine::Recovery => "recovery",
		}
	}

	/// Parse a machine from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"build" => Some(Machine::Build),

			"runtime" => Some(Machine::Runtime),

			"dev" => Some(Machine::Dev),

			"recovery" => Some(Machine::Recovery),

			_ => None,
		}
	}

	/// Every machine.
	pub fn All() -> [Self; 4] {
		[Machine::Build, Machine::Runtime, Machine::Dev, Machine::Recovery]
	}
}

/// The state of one activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {
	/// No cue has arrived.
	Idle,

	/// A cue arrived and the guard has not refused.
	Ready,

	/// The cell is active.
	Active,

	/// The cell is active but paused.
	Suspended,

	/// The cell finished or was released.
	Stopped,

	/// The cell failed.
	Failed,
}

impl State {
	/// Whether the transition from `self` to `To` is legal.
	pub fn Can_Transition(self, To:State) -> bool {
		match self {
			State::Idle => matches!(To, State::Ready | State::Failed),

			State::Ready => {
				matches!(To, State::Active | State::Stopped | State::Failed)
			},

			State::Active => {
				matches!(To, State::Suspended | State::Stopped | State::Failed)
			},

			State::Suspended => {
				matches!(To, State::Active | State::Stopped | State::Failed)
			},

			State::Stopped => matches!(To, State::Idle | State::Ready),

			State::Failed => matches!(To, State::Idle),
		}
	}

	/// The state's lowercase name.
	pub fn Name(&self) -> &'static str {
		match self {
			State::Idle => "idle",

			State::Ready => "ready",

			State::Active => "active",

			State::Suspended => "suspended",

			State::Stopped => "stopped",

			State::Failed => "failed",
		}
	}

	/// Parse a state from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"idle" => Some(State::Idle),

			"ready" => Some(State::Ready),

			"active" => Some(State::Active),

			"suspended" => Some(State::Suspended),

			"stopped" => Some(State::Stopped),

			"failed" => Some(State::Failed),

			_ => None,
		}
	}

	/// Every state.
	pub fn All() -> [Self; 6] {
		[
			State::Idle,
			State::Ready,
			State::Active,
			State::Suspended,
			State::Stopped,
			State::Failed,
		]
	}
}

/// Why an activation happened (or did not).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
	/// A caller requested it.
	Requested,

	/// A cue selected it.
	Cued,

	/// A guard allowed it.
	Allowed,

	/// A guard blocked it.
	Blocked,

	/// The capability was excluded by configuration.
	Excluded,

	/// An existing activation was reused.
	Reused,
}

impl Reason {
	/// The reason's lowercase name.
	pub fn Name(&self) -> &'static str {
		match self {
			Reason::Requested => "requested",

			Reason::Cued => "cued",

			Reason::Allowed => "allowed",

			Reason::Blocked => "blocked",

			Reason::Excluded => "excluded",

			Reason::Reused => "reused",
		}
	}

	/// Parse a reason from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"requested" => Some(Reason::Requested),

			"cued" => Some(Reason::Cued),

			"allowed" => Some(Reason::Allowed),

			"blocked" => Some(Reason::Blocked),

			"excluded" => Some(Reason::Excluded),

			"reused" => Some(Reason::Reused),

			_ => None,
		}
	}

	/// Every reason.
	pub fn All() -> [Self; 6] {
		[
			Reason::Requested,
			Reason::Cued,
			Reason::Allowed,
			Reason::Blocked,
			Reason::Excluded,
			Reason::Reused,
		]
	}
}

/// A request to activate a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cue {
	/// The cue name.
	pub Name:String,

	/// The machine that received it.
	pub Machine:Machine,
}

impl Cue {
	/// Build a cue for one machine.
	pub fn New(Name:&str, Machine:Machine) -> Self {
		Self { Name:Name.to_string(), Machine }
	}

	/// Check that the cue is named without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("activation cue has no name"));
		}

		if self.Name.contains(':')
			|| self.Name.contains(char::from(9))
			|| self.Name.contains(char::from(10))
			|| self.Name.contains(char::from(13))
		{
			return Err(String::from(
				"activation cue name contains a colon, tab, newline or \
				 carriage return",
			));
		}

		Ok(())
	}

	/// The cue's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}:{}", self.Name, self.Machine.Name())
	}

	/// Parse a cue from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Name, Machine) = Text.rsplit_once(':')?;

		let Out = Self::New(Name, Machine::Parse(Machine)?);

		Out.Check().ok()?;

		Some(Out)
	}
}

/// A condition that must allow activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guard {
	/// The guard name.
	pub Name:String,

	/// Whether the guard allows the activation.
	pub Allow:bool,
}

impl Guard {
	/// Build a guard decision.
	pub fn New(Name:&str, Allow:bool) -> Self {
		Self { Name:Name.to_string(), Allow }
	}

	/// Check that the guard is named without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("activation guard has no name"));
		}

		if self.Name.contains(':')
			|| self.Name.contains(char::from(9))
			|| self.Name.contains(char::from(10))
			|| self.Name.contains(char::from(13))
		{
			return Err(String::from(
				"activation guard name contains a colon, tab, newline or \
				 carriage return",
			));
		}

		Ok(())
	}

	/// The guard's single-line text form.
	pub fn Text(&self) -> String { format!("{}:{}", self.Name, self.Allow) }

	/// Parse a guard from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Name, Allow) = Text.rsplit_once(':')?;

		let Allow = match Allow {
			"true" => true,

			"false" => false,

			_ => return None,
		};

		let Out = Self::New(Name, Allow);

		Out.Check().ok()?;

		Some(Out)
	}
}

/// One activation: a cue, its guard, its state and its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activation {
	/// The cue that selected the cell.
	pub Cue:Cue,

	/// The guard that allowed or blocked it.
	pub Guard:Guard,

	/// The current state.
	pub State:State,

	/// Why the activation is in this state.
	pub Reason:Reason,
}

impl Activation {
	/// Build a new activation after evaluating its guard.
	pub fn New(Cue:Cue, Guard:Guard) -> Self {
		let State = match Guard.Allow {
			true => State::Ready,

			false => State::Idle,
		};

		let Reason = match Guard.Allow {
			true => Reason::Allowed,

			false => Reason::Blocked,
		};

		Self { Cue, Guard, State, Reason }
	}

	/// Transition to a new state, refusing an illegal edge.
	pub fn Transition(&mut self, To:State) -> Result<(), String> {
		if !self.State.Can_Transition(To) {
			return Err(format!(
				"activation `{}` cannot move from `{:?}` to `{:?}`",
				self.Cue.Name, self.State, To
			));
		}

		self.State = To;

		Ok(())
	}

	/// Whether the activation is currently active.
	pub fn Is_Active(&self) -> bool { self.State == State::Active }

	/// Check that the activation names its cue and guard.
	pub fn Check(&self) -> Result<(), String> {
		let Invalid = |Value:&str| {
			Value.contains(':')
				|| Value.contains(char::from(9))
				|| Value.contains(char::from(10))
				|| Value.contains(char::from(13))
		};

		if self.Cue.Name.is_empty() {
			return Err(String::from("activation has no cue name"));
		}

		if Invalid(&self.Cue.Name) {
			return Err(String::from(
				"activation cue name contains a colon, tab, newline or \
				 carriage return",
			));
		}

		if self.Guard.Name.is_empty() {
			return Err(format!(
				"activation `{}` has no guard name",
				self.Cue.Name
			));
		}

		if Invalid(&self.Guard.Name) {
			return Err(format!(
				"activation `{}` guard name contains a colon, tab, newline or \
				 carriage return",
				self.Cue.Name
			));
		}

		if self.State == State::Idle && self.Reason == Reason::Allowed {
			return Err(format!(
				"activation `{}` is idle but claims to be allowed",
				self.Cue.Name
			));
		}

		if self.State == State::Ready && self.Reason == Reason::Blocked {
			return Err(format!(
				"activation `{}` is ready but claims to be blocked",
				self.Cue.Name
			));
		}

		Ok(())
	}

	/// The activation's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}:{}:{}:{}:{}:{}",
			self.Cue.Name,
			self.Cue.Machine.Name(),
			self.Guard.Name,
			self.Guard.Allow,
			self.State.Name(),
			self.Reason.Name()
		)
	}

	/// Parse an activation from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split(':');

		let Cue_Name = Parts.next()?;

		let Machine = Machine::Parse(Parts.next()?)?;

		let Guard_Name = Parts.next()?;

		let Allow = match Parts.next()? {
			"true" => true,

			"false" => false,

			_ => return None,
		};

		let State = State::Parse(Parts.next()?)?;

		let Reason = Reason::Parse(Parts.next()?)?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self {
			Cue:Cue::New(Cue_Name, Machine),

			Guard:Guard::New(Guard_Name, Allow),

			State,

			Reason,
		};

		Out.Check().ok()?;

		Some(Out)
	}

	/// Build an activation from its four parts.
	pub fn New_With(Cue:Cue, Guard:Guard, State:State, Reason:Reason) -> Self {
		Self { Cue, Guard, State, Reason }
	}

	/// The activation's stable digest over its text form.
	pub fn Digest(&self) -> crate::Digest { crate::Digest_Of(&self.Text()) }
}

/// One invocation attempt of an activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
	/// The activation being invoked.
	pub Activation:Activation,

	/// The attempt number, starting at one.
	pub Attempt:u32,
}

impl Invocation {
	/// Start the first invocation attempt for an activation.
	pub fn New(Activation:Activation) -> Self { Self { Activation, Attempt:1 } }

	/// The next invocation attempt, saturating at the maximum attempt.
	pub fn Next(&self) -> Self {
		Self {
			Activation:self.Activation.clone(),

			Attempt:self.Attempt.saturating_add(1),
		}
	}

	/// Check that the invocation is for a valid activation and a real attempt.
	pub fn Check(&self) -> Result<(), String> {
		self.Activation.Check()?;

		if self.Attempt == 0 {
			return Err(String::from(
				"invocation attempt must be at least one",
			));
		}

		Ok(())
	}

	/// The invocation's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}:{}", self.Activation.Text(), self.Attempt)
	}

	/// Parse an invocation from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Activation_Text, Attempt_Text) = Text.rsplit_once(':')?;

		let Attempt = Attempt_Text.parse::<u32>().ok()?;

		let Out =
			Self { Activation:Activation::Parse(Activation_Text)?, Attempt };

		Out.Check().ok()?;

		Some(Out)
	}

	/// The invocation's stable digest over its text form.
	pub fn Digest(&self) -> crate::Digest { crate::Digest_Of(&self.Text()) }
}

/// The outcome of one invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
	/// The invocation completed.
	Completed,

	/// The invocation was refused by a guard or capability.
	Refused,

	/// The invocation failed.
	Failed,
}

impl Outcome {
	/// The outcome's lowercase name.
	pub fn Name(&self) -> &'static str {
		match self {
			Outcome::Completed => "completed",

			Outcome::Refused => "refused",

			Outcome::Failed => "failed",
		}
	}

	/// Parse an outcome from its lowercase or Debug name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"completed" | "Completed" => Some(Outcome::Completed),

			"refused" | "Refused" => Some(Outcome::Refused),

			"failed" | "Failed" => Some(Outcome::Failed),

			_ => None,
		}
	}

	/// Every outcome.
	pub fn All() -> [Self; 3] {
		[Outcome::Completed, Outcome::Refused, Outcome::Failed]
	}
}

/// Authoritative evidence for one invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
	/// The invocation that produced this receipt.
	pub Invocation:Invocation,

	/// What happened.
	pub Outcome:Outcome,

	/// A stable evidence/digest string.
	pub Evidence:String,
}

impl Receipt {
	/// Build a receipt.
	pub fn New(Invocation:Invocation, Outcome:Outcome, Evidence:&str) -> Self {
		Self { Invocation, Outcome, Evidence:Evidence.to_string() }
	}

	/// Whether the invocation succeeded.
	pub fn Passed(&self) -> bool { self.Outcome == Outcome::Completed }

	/// The receipt's canonical text that the digest covers.
	pub fn Text(&self) -> String {
		format!(
			"{}:{}:{}",
			self.Invocation.Text(),
			self.Outcome.Name(),
			self.Evidence
		)
	}

	/// Parse a receipt from its canonical text.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.splitn(9, ':').collect();

		if Parts.len() != 9 {
			return None;
		}

		let Invocation_Text = Parts[..7].join(":");

		let Out = Self::New(
			Invocation::Parse(&Invocation_Text)?,
			Outcome::Parse(Parts[7])?,
			Parts[8],
		);

		Out.Check().ok()?;

		Some(Out)
	}

	/// Stable digest of the cue name, attempt, outcome and evidence.
	pub fn Digest(&self) -> crate::Digest { crate::Digest_Of(&self.Text()) }

	/// Check that the receipt names its evidence and a valid attempt.
	pub fn Check(&self) -> Result<(), String> {
		self.Invocation.Activation.Check()?;

		if self.Invocation.Attempt == 0 {
			return Err(format!(
				"receipt for `{}` has attempt zero",
				self.Invocation.Activation.Cue.Name
			));
		}

		if self.Evidence.is_empty() {
			return Err(format!(
				"receipt for `{}` has no evidence",
				self.Invocation.Activation.Cue.Name
			));
		}

		if self.Evidence.contains(char::from(9))
			|| self.Evidence.contains(char::from(10))
			|| self.Evidence.contains(char::from(13))
		{
			return Err(format!(
				"receipt for `{}` has evidence with a tab, newline or \
				 carriage return",
				self.Invocation.Activation.Cue.Name
			));
		}

		Ok(())
	}
}
