//! # Store::Foundation::Vocabulary::IPC::Workspace::Open_Text_Document: wire method `workspace:openTextDocument`
//!
//! ## Contract
//!
//! - `Const`: `workspace:openTextDocument`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspace:openTextDocument`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workspace`).
pub const Const: &str = "workspace:openTextDocument";
