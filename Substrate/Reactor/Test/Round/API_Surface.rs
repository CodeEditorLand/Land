//! # Reactor::Test::Round::API_Surface: canonical downstream import forms
//!
//! ## Contract
//!
//! - `::Reactor::Actor::{Reactor, Outbox, ReactorHandle, spawn}` MUST be
//!   importable for a typed reactor, either as one grouped import or as split
//!   `use` statements, with a leading `::` on the crate name.
//! - A spawned reactor MUST handle a command and emit its event to the sink.
//!
//! ## Limits
//!
//! - Compile-surface coverage only; the full behavior lives in the other
//!   suites.
//!
//! Because: the trait `Reactor` shares its name with the crate `Reactor`, so
//! importing the trait shadows the crate name for later `use Reactor::...`
//! statements in the same module. Leading `::` names the crate explicitly.

mod Grouped_Leading {
	use ::Reactor::Actor::{Outbox, Reactor, ReactorHandle, spawn};

	struct Echo;

	impl Reactor for Echo {
		type Command = u32;

		type Event = u32;

		fn handle(&mut self, command: u32, out: &mut Outbox<u32>) {
			out.push(command);
		}
	}

	#[tokio::test]
	async fn Spawns_With_Leading_Colon_Import() {
		let (handle, task): (ReactorHandle<u32>, _) =
			spawn(Echo, 8, |event: u32| {
				assert_eq!(event, 7);
			});

		handle.send(7).await.unwrap();

		drop(handle);

		task.await.unwrap();
	}
}

mod Split {
	use ::Reactor::Actor::{Outbox, Reactor, ReactorHandle, spawn};

	struct Echo;

	impl Reactor for Echo {
		type Command = u32;

		type Event = u32;

		fn handle(&mut self, command: u32, out: &mut Outbox<u32>) {
			out.push(command);
		}
	}

	#[tokio::test]
	async fn Spawns_With_Split_Imports() {
		let (handle, task): (ReactorHandle<u32>, _) =
			spawn(Echo, 8, |_event: u32| {});

		handle.try_send(9).unwrap();

		drop(handle);

		task.await.unwrap();
	}
}
