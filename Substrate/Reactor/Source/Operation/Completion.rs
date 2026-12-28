//! # Reactor::Operation::Completion: the typed completion routed to a proactor
//!
//! ## Contract
//!
//! - `Completion<T, E>` MUST carry the settled operation's generational
//!   `RequestKey` and its `Outcome<T, E>`.
//! - It MUST be the `Completion` associated type of a `Actor::Proactor` state
//!   machine that processes operation settlements.
//!
//! ## Limits
//!
//! - One completion is sent per settled operation; stale keys never produce
//!   one.

use super::Outcome;

use crate::RequestKey;

/// A typed completion sent to a proactor when an operation settles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion<T, E> {

	/// The generational key of the operation that settled.
	pub key:RequestKey,

	/// How the operation settled, carrying its value or final error.
	pub outcome:Outcome<T, E>,
}
