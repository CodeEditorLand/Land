//! # Store::Foundation::Vocabulary::IPC::Extension_Host_Starter::Wait_For_Exit: wire method `extensionHostStarter:waitForExit`
//!
//! ## Contract
//!
//! - `Const`: `extensionHostStarter:waitForExit`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensionHostStarter:waitForExit`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/ExtensionHost/ExtensionHostRouter.rs`), Wind
/// (`extensionHostStarter`).
pub const Const: &str = "extensionHostStarter:waitForExit";
