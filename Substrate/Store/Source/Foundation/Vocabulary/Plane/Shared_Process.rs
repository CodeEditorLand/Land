//! # Store::Foundation::Vocabulary::Plane::Shared_Process: the shared process
//!
//! ## Contract
//!
//! - `Const`: `SharedProcess`; the plane name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The shared process.
///
/// Used by: Store.
pub const Const: &str = "SharedProcess";
