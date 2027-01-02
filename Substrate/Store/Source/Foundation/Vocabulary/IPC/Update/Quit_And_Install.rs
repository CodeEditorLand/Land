//! # Store::Foundation::Vocabulary::IPC::Update::Quit_And_Install: wire method `update:quitAndInstall`
//!
//! ## Contract
//!
//! - `Const`: `update:quitAndInstall`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `update:quitAndInstall`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`update`).
pub const Const: &str = "update:quitAndInstall";
