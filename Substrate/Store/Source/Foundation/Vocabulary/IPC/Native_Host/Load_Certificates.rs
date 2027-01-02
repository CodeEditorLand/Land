//! # Store::Foundation::Vocabulary::IPC::Native_Host::Load_Certificates: wire method `nativeHost:loadCertificates`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:loadCertificates`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:loadCertificates`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:loadCertificates";
