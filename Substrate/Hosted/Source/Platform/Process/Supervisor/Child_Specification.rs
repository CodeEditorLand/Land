//! # Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification: declarative specification of one supervised child
//!
//! ## Contract
//!
//! - `New(Name, Command)` starts from the documented defaults: `Immediate`
//!   readiness, `Restart_Policy::Never`, shutdown order `0`,
//!   `Ownership::Policy::Enum::Owned`, a 500 ms lease grace, a 256-chunk
//!   bounded log channel and a no-op event sink. `Name` is the stable child
//!   identity used for the named lease registry, snapshots and log correlation;
//!   it must be non-empty.
//! - `With_Readiness`, `With_Restart`, `With_Shutdown_Order`, `With_Ownership`,
//!   `With_Lease_Grace`, `With_Log_Capacity`, `With_Event_Sink` and
//!   `With_Respawn` return the specification with that field replaced.
//!   `With_Respawn` installs the product closure the per-name worker runs
//!   after the backoff delay.
//! - `Command` is the shared `Hosted::Process::Specification::Specification`: program,
//!   arguments, working directory, environment, stdin mode, kill grace and
//!   hidden-console flag. The supervisor replaces piped stdout/stderr modes
//!   with its bounded log stream; `Output::Inherit` is kept and produces no log
//!   records.
//! - `Shutdown_Order` orders `Supervisor::Runtime::Control::Stop_All::Fn`:
//!   lower values stop first, ties break by `Name`.
//! - `Ownership::Policy::Enum::Owned` attaches an owned lease to the named
//!   registry right after spawn; `Ownership::Policy::Enum::Detached` records
//!   the PID only and is never signalled.
//!
//! ## Limits
//!
//! - `Event_Sink` runs synchronously on the supervisor's tasks; a slow sink
//!   delays log draining and therefore backpressures the child's pipes.
//! - The specification is a value: changing it after
//!   `Supervisor::Runtime::Start::Fn` does not affect the running child.

/// Declarative specification of one supervised child process.
#[derive(Clone)]
pub struct ChildSpecification {
	/// Stable child identity: lease registry name, snapshot key and log
	/// correlation prefix.
	pub Name: String,

	/// Command, arguments, environment, working directory and kill grace.
	pub Command: crate::Process::Specification::Specification,

	/// Declarative readiness probe evaluated after spawn.
	pub Readiness: Readiness_Probe,

	/// Restart and backoff policy applied when the child exits on its own.
	pub Restart: Restart_Policy,

	/// Lower values stop first in
	/// `Supervisor::Runtime::Control::Stop_All::Fn`.
	pub Shutdown_Order: u32,

	/// Whether the child is owned by the host lifetime.
	pub Ownership: Policy,

	/// Grace passed to the owned lease and the tree-termination fallback.
	pub Lease_Grace: Duration,

	/// Bounded chunk capacity of each log stream channel.
	pub Log_Capacity: usize,

	/// Synchronous sink for correlated logs and lifecycle events.
	pub Event_Sink: Event_Sink,

	/// Optional product closure that rebuilds and launches the next generation.
	pub Respawn: Option<Rebuild>,
}

impl ChildSpecification {
	/// A specification for `Name` running `Command` with documented defaults.
	pub fn New(
		Name: impl Into<String>,

		Command: crate::Process::Specification::Specification,
	) -> Self {
		Self {
			Name: Name.into(),

			Command,

			Readiness: Readiness_Probe::Immediate,

			Restart: Restart_Policy::Never,

			Shutdown_Order: 0,

			Ownership: Policy::Owned,

			Lease_Grace: Duration::from_millis(500),

			Log_Capacity: 256,

			Event_Sink: Arc::new(|_Event| {}),

			Respawn: None,
		}
	}

	/// Replaces the readiness probe.
	pub fn With_Readiness(mut self, Readiness: Readiness_Probe) -> Self {
		self.Readiness = Readiness;

		self
	}

	/// Replaces the restart and backoff policy.
	pub fn With_Restart(mut self, Restart: Restart_Policy) -> Self {
		self.Restart = Restart;

		self
	}

	/// Replaces the shutdown order.
	pub fn With_Shutdown_Order(mut self, Shutdown_Order: u32) -> Self {
		self.Shutdown_Order = Shutdown_Order;

		self
	}

	/// Replaces the ownership policy.
	pub fn With_Ownership(mut self, Ownership: Policy) -> Self {
		self.Ownership = Ownership;

		self
	}

	/// Replaces the lease grace.
	pub fn With_Lease_Grace(mut self, Lease_Grace: Duration) -> Self {
		self.Lease_Grace = Lease_Grace;

		self
	}

	/// Replaces the bounded log channel capacity.
	pub fn With_Log_Capacity(mut self, Log_Capacity: usize) -> Self {
		self.Log_Capacity = Log_Capacity;

		self
	}

	/// Replaces the correlated event and log sink.
	pub fn With_Event_Sink(mut self, Event_Sink: Event_Sink) -> Self {
		self.Event_Sink = Event_Sink;

		self
	}

	/// Installs the product closure that rebuilds and launches the next generation.
	pub fn With_Respawn(mut self, Respawn: Rebuild) -> Self {
		self.Respawn = Some(Respawn);

		self
	}
}

impl std::fmt::Debug for ChildSpecification {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("ChildSpecification")
			.field("Name", &self.Name)
			.field("Program", &self.Command.Program)
			.field("Readiness", &self.Readiness)
			.field("Restart", &self.Restart)
			.field("Shutdown_Order", &self.Shutdown_Order)
			.field("Ownership", &self.Ownership)
			.field("Lease_Grace", &self.Lease_Grace)
			.field("Log_Capacity", &self.Log_Capacity)
			.field("Respawn", &self.Respawn.is_some())
			.finish()
	}
}

use std::{sync::Arc, time::Duration};

use super::{
	Readiness_Probe::Readiness_Probe,
	Respawn::Rebuild,
	Restart_Policy::Restart_Policy,
	Supervisor_Event::Event_Sink,
};
use crate::Platform::Process::Ownership::Policy::Enum as Policy;
