//! # Hosted::Persistence::Options: per-store persistence options

/// Options bound when a store is opened for one path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
	/// Domain schema identifier stored in the record envelope and enforced on
	/// every load and shared-store open. Declared identifiers resolve through
	/// `Schema_Registry`; an undeclared identifier uses the generic fallback
	/// (version `Record::CurrentVersion`, bare-map legacy payload, open
	/// entries, no domain validation).
	pub Schema: String,

	/// Delay before a queued snapshot is written by the debounced flush.
	pub Debounce: Duration,

	/// Capacity of the typed change broadcast channel.
	pub NotifyCapacity: usize,
}

impl Options {
	/// Creates options for `Schema` with a 100 ms debounce and 256-event
	/// notification capacity.
	pub fn New(Schema: impl Into<String>) -> Self {
		Self {
			Schema: Schema.into(),

			Debounce: Duration::from_millis(100),

			NotifyCapacity: 256,
		}
	}

	/// Returns these options with a different debounce delay.
	pub fn With_Debounce(mut self, Debounce: Duration) -> Self {
		self.Debounce = Debounce;

		self
	}

	/// Returns these options with a debounce delay in milliseconds.
	pub fn With_Debounce_Millis(self, Millis: u64) -> Self {
		self.With_Debounce(Duration::from_millis(Millis))
	}

	/// Returns these options with a different change broadcast capacity
	/// (clamped to at least one by `Store::Open`).
	pub fn With_Notify_Capacity(mut self, Capacity: usize) -> Self {
		self.NotifyCapacity = Capacity;

		self
	}
}

use std::time::Duration;
