//! # Reactor::Actor::Reactor: a typed synchronous command/event state machine
//!
//! ## Contract
//!
//! - `handle(command, out)` MUST process one command and push any resulting
//!   events into `out`.
//! - `on_event(event, out)` MUST be available for manual composition; the
//!   default does nothing.
//!
//! ## Limits
//!
//! - `handle` is synchronous: no awaiting, blocking or spawning inside it.
//! - The runner never calls `on_event`.

use super::Outbox;

/// A typed command/event state machine driven by `spawn`.
pub trait Reactor: Sized + Send + 'static {
	/// A command sent into the reactor.
	type Command: Send + 'static;

	/// An event emitted by the reactor.
	type Event: Send + 'static;

	/// Handle one command and push any resulting events into `out`.
	fn handle(&mut self, command: Self::Command, out: &mut Outbox<Self::Event>);

	/// Consume one of this reactor's own events when composing manually.
	fn on_event(&mut self, event: Self::Event, out: &mut Outbox<Self::Event>) {
		let _ = (event, out);
	}
}
