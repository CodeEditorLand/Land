//! # Store::Foundation::Vocabulary::Mechanism::Channel_Registration: a `channel-registration('id', handler)` call registering a channel
//!
//! ## Contract
//!
//! - `Const`: `channel-registration`; the mechanism id this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `channel-registration('id', handler)` call registering a channel.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Channels`
/// collector).
pub const Const: &str = "channel-registration";
