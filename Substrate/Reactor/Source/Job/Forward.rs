//! # Reactor::Job::Forward: route operation completions into the session actor
//!
//! ## Contract
//!
//! - `Forward<T, E>` MUST implement `Actor::Proactor` with `Completion =
//!   Completion<T, E>` and `Event = Completion<T, E>`, pushing every completion
//!   unchanged into the outbox.
//!
//! ## Limits
//!
//! - Test/runtime glue only: the sink installed by `start` re-sends each
//!   completion as `Command::Completed` into the session actor's bounded
//!   mailbox, falling back to an awaited send when the mailbox is full.

use std::marker::PhantomData;

use super::super::Actor::{Outbox, Proactor};

use crate::Completion;

/// Forwards `Operations` completions into the session actor's bounded mailbox.
pub(super) struct Forward<T, E>(pub(super) PhantomData<fn() -> (T, E)>);

impl<T, E> Proactor for Forward<T, E>
where
	T: Send + 'static,

	E: Send + 'static,

{

	type Completion = Completion<T, E>;

	type Event = Completion<T, E>;

	fn completed(
		&mut self,

		completion:Self::Completion,

		out:&mut Outbox<Self::Event>,
	) {
		out.push(completion);
	}
}
