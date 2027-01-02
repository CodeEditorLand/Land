//! # Store::Foundation::Vocabulary::Marker::Override_Config: the configuration overlay marker (`IConfigurationService.getValue`
//!
//! ## Contract
//!
//! - `Const`: `__CEL_OVERRIDE_CONFIG__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The configuration overlay marker (`IConfigurationService.getValue`
/// consult).
///
/// Used by: Rest (`Rewrite::Shapes::Program::Configuration`), the
/// `Configuration/Overlay.ts` program.
pub const Const: &str = "__CEL_OVERRIDE_CONFIG__";
