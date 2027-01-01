//! # Reactor::Routing::Health: failure-driven circuit state for one route

/// Consecutive-failure circuit state for one implementation id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
	/// Consecutive failures since the last success or reset.
	failures: u32,

	/// Successes recorded while healthy.
	successes: u64,

	/// Whether the circuit is open and the route should be skipped.
	open: bool,

	/// Consecutive failures needed to open the circuit.
	threshold: u32,
}

impl Health {
	/// Build closed health state with a failure threshold (minimum 1).
	pub const fn new(threshold: u32) -> Self {
		Self {
			failures: 0,

			successes: 0,

			open: false,

			threshold: if threshold == 0 { 1 } else { threshold },
		}
	}

	/// Whether the circuit is open.
	pub const fn is_open(&self) -> bool { self.open }

	/// Current consecutive failure count.
	pub const fn failures(&self) -> u32 { self.failures }

	/// Recorded successes.
	pub const fn successes(&self) -> u64 { self.successes }

	/// Failure threshold that opens the circuit.
	pub const fn threshold(&self) -> u32 { self.threshold }

	/// Record a successful delivery, closing the circuit and clearing failures.
	pub fn record_success(&mut self) {
		self.failures = 0;

		self.open = false;

		self.successes = self.successes.saturating_add(1);
	}

	/// Record a failure and open the circuit at the threshold.
	pub fn record_failure(&mut self) {
		self.failures = self.failures.saturating_add(1);

		if self.failures >= self.threshold {
			self.open = true;
		}
	}

	/// Close the circuit and clear consecutive failures, allowing a probe.
	pub fn reset(&mut self) {
		self.failures = 0;

		self.open = false;
	}
}
