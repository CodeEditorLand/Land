//! # Store::Foundation::Vocabulary::IPC::Cocoon::Extension_Host_Message: wire method `cocoon:extensionHostMessage`
//!
//! ## Contract
//!
//! - `Const`: `cocoon:extensionHostMessage`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `cocoon:extensionHostMessage`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`cocoon`).
pub const Const: &str = "cocoon:extensionHostMessage";
