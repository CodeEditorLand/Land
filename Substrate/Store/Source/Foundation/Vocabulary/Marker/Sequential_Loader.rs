//! # Store::Foundation::Vocabulary::Marker::Sequential_Loader: the marker line the sequential loader module carries
//!
//! ## Contract
//!
//! - `Const`: `/*! Sequential dynamic import loader */`; the marker this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The marker line the sequential loader module carries.
///
/// Used by: Rest (`Sequential`, `Sequential/Loader.ts`).
pub const Const: &str = "/*! Sequential dynamic import loader */";
