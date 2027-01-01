//! # Reactor::Test::Round::Actor_Orders_Replies_And_Batches: typed actor runner
//!
//! ## Contract
//!
//! - `Actor::spawn` MUST handle commands in FIFO order and reply through
//!   command-carried oneshot channels in that order.
//! - A capacity-one handle MUST refuse a second queued command with `Full`.
//! - The runner MUST process the first command without waiting for a full
//!   batch, and MUST batch at most 64 queued commands per drain.
//! - `Outbox` MUST collect events in push order; `on_event` MUST default to a
//!   no-op available for manual composition.
//!
//! ## Limits
//!
//! - Uses the current-thread Tokio test runtime so queued commands are not
//!   drained until the test yields.

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use Reactor::Actor::{Outbox, Reactor as ReactorTrait, spawn};

use tokio::sync::{mpsc, mpsc::error::TrySendError, oneshot};

enum Command {

	Add(u32, oneshot::Sender<u32>),

	Sum(oneshot::Sender<u32>),
}

enum Event {

	Added(u32),
}

struct Counter {

	total:u32,

	handled:Arc<AtomicUsize>,
}

impl ReactorTrait for Counter {

	type Command = Command;

	type Event = Event;

	fn handle(&mut self, command:Command, out:&mut Outbox<Event>) {
		match command {
			Command::Add(value, reply) => {
				self.total += value;

				self.handled.fetch_add(1, Ordering::SeqCst);

				out.push(Event::Added(value));

				let _ = reply.send(self.total);
			},

			Command::Sum(reply) => {
				self.handled.fetch_add(1, Ordering::SeqCst);

				let _ = reply.send(self.total);
			},
		}
	}
}

#[tokio::test]
async fn Orders_Commands_And_Replies_In_Order() {

	let handled = Arc::new(AtomicUsize::new(0));

	let events = Arc::new(Mutex::new(Vec::new()));

	let sink_events = events.clone();

	let (handle, task) = spawn(
		Counter { total:0, handled:handled.clone() },

		1,

		move |event:Event| {
			let Event::Added(value) = event;

			sink_events.lock().unwrap().push(value);
		},
	);

	assert!(!handle.is_closed());

	// Capacity one: the first command fills the queue and the second is
	// refused before the runner is polled.
	let (first_reply, _first_response) = oneshot::channel();

	assert!(handle.try_send(Command::Add(1, first_reply)).is_ok());

	let (refused_reply, _refused_response) = oneshot::channel();

	assert!(matches!(
		handle.try_send(Command::Sum(refused_reply)),

		Err(TrySendError::Full(_))
	));

	// Async sends wait for capacity; replies arrive in send order.
	// The first command added 1 before the loop's replies were tracked.
	let mut expected = 1u32;

	let mut pending = Vec::new();

	for value in 2..=10u32 {
		let (reply, response) = oneshot::channel();

		handle.send(Command::Add(value, reply)).await.unwrap();

		expected += value;

		pending.push((expected, response));
	}

	let (reply, response) = oneshot::channel();

	handle.send(Command::Sum(reply)).await.unwrap();

	for (expected, response) in pending {
		assert_eq!(response.await.unwrap(), expected);
	}

	assert_eq!(response.await.unwrap(), 55);

	assert_eq!(handled.load(Ordering::SeqCst), 11);

	assert_eq!(*events.lock().unwrap(), vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

	assert!(!handle.is_closed());

	// Clone shares the same command port.
	let clone = handle.clone();

	let (reply, response) = oneshot::channel();

	clone.send(Command::Sum(reply)).await.unwrap();

	assert_eq!(response.await.unwrap(), 55);

	drop(clone);

	drop(handle);

	task.await.unwrap();

	assert_eq!(handled.load(Ordering::SeqCst), 12);
}

enum BatchCommand {

	Mark(u32),
}

enum BatchEvent {

	BatchStart,

	Seen(u32),
}

struct Batcher;

impl ReactorTrait for Batcher {

	type Command = BatchCommand;

	type Event = BatchEvent;

	fn handle(&mut self, command:BatchCommand, out:&mut Outbox<BatchEvent>) {
		let BatchCommand::Mark(value) = command;

		// The outbox is fresh for every batch, so the first event marks the
		// batch boundary.
		if out.is_empty() {
			out.push(BatchEvent::BatchStart);
		}

		out.push(BatchEvent::Seen(value));
	}
}

#[tokio::test]
async fn Batches_At_Most_Sixty_Four_Commands_In_Order() {

	let (sender, mut receiver) = mpsc::unbounded_channel();

	let (handle, task) = spawn(Batcher, 256, move |event:BatchEvent| {
		sender.send(event).unwrap();
	});

	for value in 1..=130u32 {
		handle.try_send(BatchCommand::Mark(value)).unwrap();
	}

	// The runner has not been polled yet on the current-thread runtime, so all
	// 130 commands are queued before the first batch drains.
	drop(handle);

	let mut batches = 0usize;

	let mut seen = Vec::new();

	let mut batch_sizes = Vec::new();

	let mut current = 0usize;

	while seen.len() < 130 {
		match receiver.recv().await.unwrap() {
			BatchEvent::BatchStart => {
				if current > 0 {
					batch_sizes.push(current);

					current = 0;
				}

				batches += 1;
			},

			BatchEvent::Seen(value) => {
				seen.push(value);

				current += 1;
			},
		}
	}

	batch_sizes.push(current);

	assert_eq!(seen, (1..=130).collect::<Vec<_>>());

	assert_eq!(batches, 3);

	assert_eq!(batch_sizes, vec![64, 64, 2]);

	task.await.unwrap();

	assert!(receiver.recv().await.is_none());
}

#[test]
fn Outbox_And_Default_On_Event_Are_Usable_For_Manual_Composition() {

	struct Sink;

	impl ReactorTrait for Sink {
		type Command = u32;

		type Event = u32;

		fn handle(&mut self, command:u32, out:&mut Outbox<u32>) {
			out.push(command);
		}
	}

	let mut sink = Sink;

	let mut outbox = Outbox::new();

	assert!(outbox.is_empty());

	assert_eq!(outbox.len(), 0);

	// The default on_event consumes its own event without emitting anything.
	sink.on_event(7, &mut outbox);

	assert!(outbox.is_empty());

	sink.handle(5, &mut outbox);

	assert_eq!(outbox.len(), 1);

	assert!(!outbox.is_empty());

	outbox.extend([6, 7]);

	assert_eq!(outbox.into_iter().collect::<Vec<_>>(), vec![5, 6, 7]);
}

#[tokio::test]
async fn Closing_Handle_Refuses_New_Commands_And_Drains_Queued() {

	let (handle, task) = spawn(
		Counter { total:0, handled:Arc::new(AtomicUsize::new(0)) },

		8,

		|_event:Event| {},
	);

	let clone = handle.clone();

	let (reply, response) = oneshot::channel();

	handle.try_send(Command::Add(4, reply)).unwrap();

	handle.close();

	assert!(handle.is_closed());

	assert!(clone.is_closed());

	let (refused_reply, _refused_response) = oneshot::channel();

	assert!(matches!(
		clone.try_send(Command::Add(1, refused_reply)),

		Err(TrySendError::Closed(_))
	));

	let (refused_reply, _refused_response) = oneshot::channel();

	assert!(clone.send(Command::Add(1, refused_reply)).await.is_err());

	// The already queued command still drains and replies after close.
	assert_eq!(response.await.unwrap(), 4);

	drop(clone);

	drop(handle);

	task.await.unwrap();
}
