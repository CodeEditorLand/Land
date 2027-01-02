//! # Store::Foundation::Vocabulary::IPC::Mountain::Invoke: the Tauri command the renderer invokes to reach Mountain's IPC
//!
//! ## Contract
//!
//! - `Const`: `MountainIPCInvoke`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The Tauri command the renderer invokes to reach Mountain's IPC.
///
/// Used by: Mountain (`Binary::IPC::InvokeCommand`), Rest (`Boot/Main.ts`,
/// `Enablement/Store.ts`, `Enablement/Remove.ts`).
pub const Const: &str = "MountainIPCInvoke";
