//! # Store::Foundation::Vocabulary::IPC::URL::Register_External_URI_Opener: wire method `url:registerExternalUriOpener`
//!
//! ## Contract
//!
//! - `Const`: `url:registerExternalUriOpener`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `url:registerExternalUriOpener`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`url`).
pub const Const: &str = "url:registerExternalUriOpener";
