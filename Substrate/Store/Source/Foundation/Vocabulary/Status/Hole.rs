//! # Store::Foundation::Vocabulary::Status::Hole: a surface a collector expects but does not find
//!
//! ## Contract
//!
//! - `Const`: `Hole`; the status word this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A surface a collector expects but does not find.
///
/// Used by: Store (`Surface` validation and census), Maintain.
pub const Const: &str = "Hole";
