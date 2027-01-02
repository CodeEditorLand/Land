//! # Store::Foundation::Vocabulary::Marker::Override_Storage: the storage overlay marker (`AbstractStorageService` reads)
//!
//! ## Contract
//!
//! - `Const`: `__CEL_OVERRIDE_STORAGE__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The storage overlay marker (`AbstractStorageService` reads).
///
/// Used by: Rest (`Rewrite::Shapes::Program::Enablement`), the
/// `Enablement/Get*.ts` programs.
pub const Const: &str = "__CEL_OVERRIDE_STORAGE__";
