//! # Store::Foundation::Vocabulary::Mechanism::IPC_Renderer: an `ipcRenderer.invoke/send/on` call
//!
//! ## Contract
//!
//! - `Const`: `ipcRenderer`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// An `ipcRenderer.invoke/send/on` call.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "ipcRenderer";
