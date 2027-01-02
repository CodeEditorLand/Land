//! # Store::Foundation::Vocabulary::Marker::Error_Global: the `performance.mark` prefix for an uncaught window error
//!
//! ## Contract
//!
//! - `Const`: `land:error:global:`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `performance.mark` prefix for an uncaught window error.
///
/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
pub const Const: &str = "land:error:global:";
