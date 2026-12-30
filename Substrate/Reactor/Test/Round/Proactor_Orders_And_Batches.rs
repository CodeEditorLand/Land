//! # Reactor::Test::Round::Proactor_Orders_And_Batches: completion-driven runner
//!
//! ## Contract
//!
//! - `Actor::Proactor` is the completion-event counterpart to `Reactor`.
//! - `Actor::spawn_proactor` MUST handle completions in FIFO order, in batches
//!   of at most 64, and emit outbox events in order.
//!
//! ## Limits
//!
//! - Uses the current-thread Tokio test runtime so all completions are queued
//!   before the runner is polled.

use Reactor::Actor::{Outbox, Proactor, ProactorHandle, spawn_proactor};

use tokio::sync::mpsc;

enum Completion {

	Done(u32),
}

enum Event {

	BatchStart,

	Done(u32),
}

struct Collector;

impl Proactor for Collector {

	type Completion = Completion;

	type Event = Event;

	fn completed(&mut self, completion:Completion, out:&mut Outbox<Event>) {
		let Completion::Done(value) = completion;

		if out.is_empty() {
			out.push(Event::BatchStart);
		}

		out.push(Event::Done(value));
	}
}

#[tokio::test]
async fn Orders_And_Batches_Completions() {

	let (sender, mut receiver) = mpsc::unbounded_channel();

	let (handle, task):(ProactorHandle<Completion>, _) =
		spawn_proactor(Collector, 256, move |event:Event| {
			sender.send(event).unwrap();
		});

	for value in 1..=70u32 {
		handle.try_send(Completion::Done(value)).unwrap();
	}

	drop(handle);

	let mut batches = 0usize;

	let mut done = Vec::new();

	let mut batch_sizes = Vec::new();

	let mut current = 0usize;

	while done.len() < 70 {
		match receiver.recv().await.unwrap() {
			Event::BatchStart => {
				if current > 0 {
					batch_sizes.push(current);

					current = 0;
				}

				batches += 1;
			},

			Event::Done(value) => {
				done.push(value);

				current += 1;
			},
		}
	}

	batch_sizes.push(current);

	assert_eq!(done, (1..=70).collect::<Vec<_>>());

	assert_eq!(batches, 2);

	assert_eq!(batch_sizes, vec![64, 6]);

	task.await.unwrap();

	assert!(receiver.recv().await.is_none());
}
