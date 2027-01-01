//! # Reactor::Actor::Runner: the shared bounded batching loop
//!
//! ## Contract
//!
//! - `run` MUST take the first item with `recv`, then take up to 63 more
//!   already-queued items with `recv_many` (batch <= 64), call `handler` once
//!   per item in FIFO order, and pass the batch's outbox events to `sink` in
//!   order.
//! - `run` MUST NOT wait for a full batch: when no more items are queued it
//!   handles the first item immediately.
//!
//! ## Limits
//!
//! - One receiver, one handler and one sink per task; `run` ends when the
//!   channel is closed and drained.

use super::Outbox;

/// Run the bounded batching loop over a typed item channel.
pub(super) async fn run<C, E, H, S>(
	mut handler: H,

	mut receiver: tokio::sync::mpsc::Receiver<C>,

	mut sink: S,
) where
	C: Send + 'static,
	E: Send + 'static,
	H: FnMut(C, &mut Outbox<E>),
	S: FnMut(E), {
	let mut batch: Vec<C> = Vec::with_capacity(64);

	loop {
		batch.clear();

		let Some(first) = receiver.recv().await else {
			break;
		};

		batch.push(first);

		let queued = receiver.len().min(63);

		if queued > 0 {
			receiver.recv_many(&mut batch, queued).await;
		}

		let mut outbox = Outbox::<E>::new();

		for item in batch.drain(..) {
			handler(item, &mut outbox);
		}

		for event in outbox {
			sink(event);
		}
	}
}
