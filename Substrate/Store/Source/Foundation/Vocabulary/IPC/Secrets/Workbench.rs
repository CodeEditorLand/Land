//! # Store::Foundation::Vocabulary::IPC::Secrets::Workbench: wire method `secrets:workbench`
//!
//! ## Contract
//!
//! - `Const`: `secrets:workbench`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `secrets:workbench`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`,
/// `WindServiceHandlers/Editor/Secrets`), Sky
/// (`Bridge/Function/InstallSecretStorageProvider`), Wind (`IPC/Channel.
/// Table.ts` mirror).
pub const Const: &str = "secrets:workbench";
