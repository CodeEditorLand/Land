//! # Store::Foundation::Vocabulary::IPC::Native_Host::Move_Item_To_Trash: wire method `nativeHost:moveItemToTrash`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:moveItemToTrash`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:moveItemToTrash`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:moveItemToTrash";
