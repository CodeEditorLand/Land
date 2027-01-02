//! # Store::Foundation::Vocabulary::IPC::Languages::Get_Languages: wire method `languages:getLanguages`
//!
//! ## Contract
//!
//! - `Const`: `languages:getLanguages`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `languages:getLanguages`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`languages`).
pub const Const: &str = "languages:getLanguages";
