//! # Reactor::Actor::ProactorHandle: a cloneable typed completion handle
//!
//! ## Contract
//!
//! - A `ProactorHandle<C>` MUST expose the same bounded `send`, `try_send` and
//!   `is_closed` surface as `ReactorHandle<C>`, carrying completions of type
//!   `C`.
//!
//! ## Limits
//!
//! - It is the same handle type under a completion-facing name.

/// A cloneable typed completion handle to a spawned proactor.
pub type ProactorHandle<C> = super::ReactorHandle<C>;
