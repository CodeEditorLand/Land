//! # Store::Foundation::Vocabulary::Mechanism::Channel_Call: an `IChannel.call(command, arg)` call
//!
//! ## Contract
//!
//! - `Const`: `channel-call`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// An `IChannel.call(command, arg)` call.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "channel-call";
