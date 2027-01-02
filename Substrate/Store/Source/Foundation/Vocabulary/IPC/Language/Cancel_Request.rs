//! # Store::Foundation::Vocabulary::IPC::Language::Cancel_Request: wire method `language:cancelRequest`
//!
//! ## Contract
//!
//! - `Const`: `language:cancelRequest`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `language:cancelRequest`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`language`).
pub const Const: &str = "language:cancelRequest";
