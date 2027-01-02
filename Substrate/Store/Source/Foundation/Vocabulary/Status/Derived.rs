//! # Store::Foundation::Vocabulary::Status::Derived: a collector derives the surface from the tree
//!
//! ## Contract
//!
//! - `Const`: `Derived`; the status word this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A collector derives the surface from the tree.
///
/// Used by: Store (`Mechanism`, `Surface`), Maintain.
pub const Const: &str = "Derived";
