//! # Reactor::Actor::Proactor: a typed completion/event state machine
//!
//! ## Contract
//!
//! - `completed(completion, out)` MUST process one completion and push any
//!   resulting events into `out`.
//!
//! ## Limits
//!
//! - The completion-event counterpart to `Reactor`: it handles completions
//!   instead of commands and has no `on_event` hook.
//! - `crate::Operation` drives this trait unchanged: its `Operations` runtime
//!   sends typed `Completion<T, E>` values through the same bounded,
//!   batch-of-64 runner, so a proactor state machine needs no new trait to
//!   process operation settlements.

use super::Outbox;

/// A typed completion/event state machine driven by `spawn_proactor`.
pub trait Proactor: Sized + Send + 'static {
	/// A completion sent into the proactor.
	type Completion: Send + 'static;

	/// An event emitted by the proactor.
	type Event: Send + 'static;

	/// Handle one completion and push any resulting events into `out`.
	fn completed(
		&mut self,

		completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	);
}
