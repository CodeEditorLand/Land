//! # Store::Foundation::Vocabulary::Mechanism::Mountain_IPC_Invoke: a `MountainIPCInvoke` method literal/prefix
//!
//! ## Contract
//!
//! - `Const`: `mountain-ipc-invoke`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `MountainIPCInvoke` method literal/prefix.
///
/// Used by: Store (Mechanism rows), Mountain (IPC dispatch), Rest
/// (`Rewrite::Shapes::Program` Boot/Enablement programs).
pub const Const: &str = "mountain-ipc-invoke";
