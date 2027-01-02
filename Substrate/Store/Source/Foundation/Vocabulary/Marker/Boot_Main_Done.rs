//! # Store::Foundation::Vocabulary::Marker::Boot_Main_Done: the boot mark after `result.main(configuration)` completes
//!
//! ## Contract
//!
//! - `Const`: `land:wb:mainDone`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark after `result.main(configuration)` completes.
///
/// Used by: Rest (`Boot/Main.ts`).
pub const Const: &str = "land:wb:mainDone";
