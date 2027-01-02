//! # Store::Foundation::Vocabulary::Mechanism::Tauri_Command: a `#[tauri::command]` / `invoke_handler!` command
//!
//! ## Contract
//!
//! - `Const`: `tauri-command`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `#[tauri::command]` / `invoke_handler!` command.
///
/// Used by: Store (Mechanism rows), Mountain (IPC dispatch).
pub const Const: &str = "tauri-command";
