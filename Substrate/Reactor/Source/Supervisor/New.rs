//! # Reactor::Supervisor::New: build an empty supervisor
//!
//! ## Contract
//!
//! - `new()` MUST build a supervisor with an empty task set, no children, no
//!   abort handles, the next child id at zero and zero restarts.
//! - `Default` MUST equal `new()`.
//!
//! ## Limits
//!
//! - `new` does not spawn anything and needs no Tokio runtime context; spawning
//!   a child does.

impl<T> super::Supervisor<T> {
	/// Build an empty supervisor.
	pub fn new() -> Self {
		Self {
			tasks: tokio::task::JoinSet::new(),

			children: bbtree::unsync::BBTreeMap::new(),

			handles: bbtree::unsync::BBTreeMap::new(),

			next_id: 0,

			restarts_total: 0,
		}
	}
}

impl<T> Default for super::Supervisor<T> {
	fn default() -> Self { Self::new() }
}
