//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Cursor_Screen_Point: wire method `nativeHost:getCursorScreenPoint`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getCursorScreenPoint`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getCursorScreenPoint`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getCursorScreenPoint";
