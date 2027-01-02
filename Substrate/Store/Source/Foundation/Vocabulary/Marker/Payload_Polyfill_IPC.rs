//! # Store::Foundation::Vocabulary::Marker::Payload_Polyfill_IPC: the Electron `ipcRenderer` shim payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_POLYFILL_IPC_RENDERER__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The Electron `ipcRenderer` shim payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Polyfill/IPCRenderer.ts` bundle.
pub const Const: &str = "__LAND_POLYFILL_IPC_RENDERER__";
