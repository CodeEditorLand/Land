//! # Store::Foundation::Vocabulary::IPC::Language::Get_Languages: wire method `language:getLanguages`
//!
//! ## Contract
//!
//! - `Const`: `language:getLanguages`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `language:getLanguages`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`language`).
pub const Const: &str = "language:getLanguages";
