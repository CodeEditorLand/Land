//! # Store::Foundation::Vocabulary::Marker::Boot_Main_Error: the boot mark when `result.main(configuration)` throws
//!
//! ## Contract
//!
//! - `Const`: `land:wb:mainError`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark when `result.main(configuration)` throws.
///
/// Used by: Rest (`Boot/Main.ts`).
pub const Const: &str = "land:wb:mainError";
