//! # Store::Foundation::Vocabulary::Marker::Boot_Resolve_Config: the boot mark before the window configuration resolves
//!
//! ## Contract
//!
//! - `Const`: `land:wb:resolveConfig`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark before the window configuration resolves.
///
/// Used by: Rest (`Boot/ResolveConfig.ts`).
pub const Const: &str = "land:wb:resolveConfig";
