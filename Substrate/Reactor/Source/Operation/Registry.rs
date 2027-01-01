//! # Reactor::Operation::Registry: the live-operation slab and its key index
//!
//! ## Contract
//!
//! - `insert` MUST store the pending operation in the generational
//!   `RequestSlab` and remember its key for `cancel_all`.
//! - `remove(key)` MUST return the pending operation only when `key` is live
//!   and MUST drop it from the key index; a stale key MUST return `None`.
//! - `drain` MUST take every live key and its pending operation.
//! - `len` MUST report the number of live operations.
//!
//! ## Limits
//!
//! - Not synchronized by itself; `Inner::registry` guards it with a mutex.
//! - The key index is bounded by the in-flight bound and never outlives the
//!   slab entry it names.

use crate::{RequestKey, RequestSlab};
use super::Pending;

/// The live-operation table: a generational slab plus its current keys.
pub(super) struct Registry<T, E> {
	/// Generational slot storage; stale keys are rejected by the slab.
	pub(super) slab: RequestSlab<Pending<T, E>>,

	/// Keys currently present in `slab` (used by `cancel_all`).
	pub(super) live: Vec<RequestKey>,
}

impl<T, E> Registry<T, E> {
	/// Build an empty registry.
	pub(super) fn new() -> Self {
		Self { slab: RequestSlab::new(), live: Vec::new() }
	}

	/// Insert one pending operation and return its fresh key.
	pub(super) fn insert(&mut self, pending: Pending<T, E>) -> RequestKey {
		let key = self.slab.insert(pending);

		self.live.push(key);

		key
	}

	/// Remove the pending operation addressed by `key`, or `None` when stale.
	pub(super) fn remove(&mut self, key: RequestKey) -> Option<Pending<T, E>> {
		let pending = self.slab.remove(key)?;

		if let Some(index) = self.live.iter().position(|live| *live == key) {
			self.live.swap_remove(index);
		}

		Some(pending)
	}

	/// Drain every live key and its pending operation.
	pub(super) fn drain(&mut self) -> Vec<(RequestKey, Pending<T, E>)> {
		let keys = std::mem::take(&mut self.live);

		keys.into_iter()
			.filter_map(|key| {
				self.slab.remove(key).map(|pending| (key, pending))
			})
			.collect()
	}

	/// Number of live operations.
	pub(super) fn len(&self) -> usize { self.slab.len() }
}
