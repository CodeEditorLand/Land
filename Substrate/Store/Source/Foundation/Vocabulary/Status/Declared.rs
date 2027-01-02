//! # Store::Foundation::Vocabulary::Status::Declared: a surface declared by a contract rather than read from the tree
//!
//! ## Contract
//!
//! - `Const`: `Declared`; the status word this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A surface declared by a contract rather than read from the tree.
///
/// Used by: Store (`Surface` validation and census), Maintain.
pub const Const: &str = "Declared";
