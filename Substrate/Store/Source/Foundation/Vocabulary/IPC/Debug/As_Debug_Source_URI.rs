//! # Store::Foundation::Vocabulary::IPC::Debug::As_Debug_Source_URI: wire method `debug:asDebugSourceUri`
//!
//! ## Contract
//!
//! - `Const`: `debug:asDebugSourceUri`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:asDebugSourceUri`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/SourceControl/Debug/route.rs`), Grove
/// (`CommandSurface/DebugNamespace`).
pub const Const: &str = "debug:asDebugSourceUri";
