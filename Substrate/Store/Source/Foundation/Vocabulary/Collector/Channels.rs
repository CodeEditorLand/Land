//! # Store::Foundation::Vocabulary::Collector::Channels: the channel-registration collector (`Fact::Declaration::Channels`)
//!
//! ## Contract
//!
//! - `Const`: `Channels`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The channel-registration collector (`Fact::Declaration::Channels`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Channels";
