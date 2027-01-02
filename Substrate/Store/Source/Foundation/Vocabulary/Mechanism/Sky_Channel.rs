//! # Store::Foundation::Vocabulary::Mechanism::Sky_Channel: a `sky://` channel name
//!
//! ## Contract
//!
//! - `Const`: `sky-channel`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `sky://` channel name.
///
/// Used by: Store (Mechanism rows), Sky (bridge).
pub const Const: &str = "sky-channel";
