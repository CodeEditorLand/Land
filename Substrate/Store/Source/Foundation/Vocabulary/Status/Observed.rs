//! # Store::Foundation::Vocabulary::Status::Observed: a surface observed at run time
//!
//! ## Contract
//!
//! - `Const`: `Observed`; the status word this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A surface observed at run time.
///
/// Used by: Store (`Surface` validation and census), Maintain.
pub const Const: &str = "Observed";
