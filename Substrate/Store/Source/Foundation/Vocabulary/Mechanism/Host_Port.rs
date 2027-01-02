//! # Store::Foundation::Vocabulary::Mechanism::Host_Port: a `Host.Contract` port
//!
//! ## Contract
//!
//! - `Const`: `host-port`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `Host.Contract` port.
///
/// Used by: Store (Mechanism rows), Host contracts.
pub const Const: &str = "host-port";
