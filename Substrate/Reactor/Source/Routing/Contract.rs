//! # Reactor::Routing::Contract: observable behaviour required from a route

use super::Kind;

/// Behavioural requirements for one surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Contract {
	/// Request, notification, event or stream shape.
	pub kind: Kind,

	/// Whether relative delivery order is observable.
	pub ordered: bool,

	/// Whether the operation supports cooperative cancellation.
	pub cancellable: bool,

	/// Whether the operation may change observable state.
	pub mutating: bool,

	/// Whether repeating the operation has the same effect as doing it once.
	pub idempotent: bool,
}

impl Contract {
	/// A conservative unary request contract.
	pub const fn Request() -> Self {
		Self {
			kind: Kind::Request,

			ordered: false,

			cancellable: true,

			mutating: true,

			idempotent: false,
		}
	}

	/// A read-only request that may safely be repeated.
	pub const fn ReadOnlyRequest() -> Self {
		Self {
			kind: Kind::Request,

			ordered: false,

			cancellable: true,

			mutating: false,

			idempotent: true,
		}
	}

	/// A fire-and-forget notification.
	pub const fn Notification() -> Self {
		Self {
			kind: Kind::Notification,

			ordered: true,

			cancellable: false,

			mutating: true,

			idempotent: false,
		}
	}

	/// A one-way event broadcast.
	pub const fn Event() -> Self {
		Self {
			kind: Kind::Event,

			ordered: true,

			cancellable: false,

			mutating: false,

			idempotent: true,
		}
	}

	/// A streaming request.
	pub const fn Stream() -> Self {
		Self {
			kind: Kind::Stream,

			ordered: true,

			cancellable: true,

			mutating: true,

			idempotent: false,
		}
	}

	/// Whether a failed attempt may be retried under this contract.
	pub const fn retry_safe(&self) -> bool { self.idempotent }

	/// Return a copy with the ordering requirement replaced.
	pub const fn ordered(mut self, ordered: bool) -> Self {
		self.ordered = ordered;

		self
	}

	/// Return a copy with the cancellation requirement replaced.
	pub const fn cancellable(mut self, cancellable: bool) -> Self {
		self.cancellable = cancellable;

		self
	}

	/// Return a copy with the mutation requirement replaced.
	pub const fn mutating(mut self, mutating: bool) -> Self {
		self.mutating = mutating;

		self
	}

	/// Return a copy with the idempotence property replaced.
	pub const fn idempotent(mut self, idempotent: bool) -> Self {
		self.idempotent = idempotent;

		self
	}
}
