//! # Reactor::Operation::Operations::Admit: register and spawn one operation
//!
//! ## Contract
//!
//! - `admit` MUST create the cancellation watch and reply oneshot, insert a
//!   `Pending` into the registry under a fresh key, count `submitted` and
//!   `active`, build the armed `OperationHandle`, and spawn the attempt loop
//!   with the already-acquired permit.
//! - No await point may occur between inserting the pending entry and spawning
//!   the task, so a concurrent settlement cannot race admission.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; the caller has already
//!   checked mailbox closure and acquired a permit.
//! - The caller's future/factory is moved into the spawned task only; the
//!   runtime stores no future in the registry.

use std::{
	future::Future,
	sync::{Arc, atomic::Ordering},
	time::Duration,
};

use tokio::sync::{OwnedSemaphorePermit, oneshot, watch};

use super::super::{
	AttemptPolicy,
	Inner,
	Lock_Impl,
	OperationHandle,
	Pending,
	Run_Impl,
};

/// Insert one admitted operation and spawn its task on the current runtime.
pub(super) fn admit<T, E, F, Fut, P>(
	inner:&Arc<Inner<T, E>>,

	permit:OwnedSemaphorePermit,

	factory:F,

	policy:P,

	timeout:Option<Duration>,
) -> OperationHandle<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static,

	F: FnMut(u32) -> Fut + Send + 'static,

	Fut: Future<Output = Result<T, E>> + Send + 'static,

	P: AttemptPolicy<E>, {

	let (cancel, cancel_receiver) = watch::channel(false);

	let (reply, receiver) = oneshot::channel();

	let key = {
		let mut registry = Lock_Impl::lock(&inner.registry);

		let key = registry.insert(Pending { cancel:cancel.clone(), reply });

		inner.metrics.submitted.fetch_add(1, Ordering::Relaxed);

		inner.metrics.active.fetch_add(1, Ordering::Relaxed);

		key
	};

	let handle = OperationHandle::new(key, receiver, cancel);

	tokio::spawn(Run_Impl::run(
		inner.clone(),

		key,

		permit,

		cancel_receiver,

		factory,

		policy,

		timeout,
	));

	handle
}
