//! # Store::Foundation::Vocabulary::Plane::Artifact: a placed artefact
//!
//! ## Contract
//!
//! - `Const`: `Artifact`; the plane name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A placed artefact.
///
/// Used by: Store.
pub const Const: &str = "Artifact";
