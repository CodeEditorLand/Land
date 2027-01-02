//! # Store::Foundation::Vocabulary::Marker::Error_Rejection: the `performance.mark` prefix for a rejected promise
//!
//! ## Contract
//!
//! - `Const`: `land:error:rejection:`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `performance.mark` prefix for a rejected promise.
///
/// Used by: Rest (`Boot/Listeners.ts`), Mountain (diagnostics reader).
pub const Const: &str = "land:error:rejection:";
