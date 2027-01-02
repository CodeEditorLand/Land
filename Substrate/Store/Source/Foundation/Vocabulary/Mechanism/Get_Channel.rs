//! # Store::Foundation::Vocabulary::Mechanism::Get_Channel: a `getChannel(name)` caller in the renderer main process
//!
//! ## Contract
//!
//! - `Const`: `getChannel`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `getChannel(name)` caller in the renderer main process.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "getChannel";
