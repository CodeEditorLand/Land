//! # Reactor::Supervisor::Spawn_Restartable: spawn a child with a restart budget
//!
//! ## Contract
//!
//! - `spawn_restartable(factory, policy)` MUST build a type-erased factory,
//!   invoke it once for the first attempt, spawn that future as a child, and
//!   register the factory and `policy.max_restarts()` for later panics.
//! - When the child panics and restarts remain, the supervisor MUST invoke the
//!   factory again and spawn the new future under the same `ChildId`.
//! - Normal completion, abort and cancellation MUST NOT invoke the factory
//!   again.
//!
//! ## Limits
//!
//! - The first factory invocation runs synchronously in the caller; a panic
//!   there propagates to the caller and no child is registered.
//! - Each attempt future is boxed (`Pin<Box<dyn Future + Send>>`) so one
//!   supervisor can hold children with different concrete future types; one
//!   heap allocation per attempt is the cost of heterogeneous restarts.
//! - Requires a Tokio runtime context; panics otherwise.

use std::{future::Future, pin::Pin};

use super::{ChildId, Factory, RestartPolicy};

impl<T> super::Supervisor<T>
where
	T: Send + 'static,
{
	/// Spawn a child whose factory may be invoked again after panics.
	pub fn spawn_restartable<F, Fut>(
		&mut self,

		mut factory:F,

		policy:RestartPolicy,
	) -> ChildId
	where
		F: FnMut() -> Fut + Send + 'static,
		Fut: Future<Output = T> + Send + 'static, {
		let mut factory:Factory<T> = Box::new(
			move || -> Pin<Box<dyn Future<Output = T> + Send + 'static>> {
				let future = factory();

				Box::pin(future)
			},
		);

		let first = factory();

		let abort = self.tasks.spawn(first);

		self.register(abort, Some(factory), policy.max_restarts())
	}
}
