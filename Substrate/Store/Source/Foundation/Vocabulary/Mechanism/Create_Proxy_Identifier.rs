//! # Store::Foundation::Vocabulary::Mechanism::Create_Proxy_Identifier: a `createProxyIdentifier('MainThreadX')` declaration
//!
//! ## Contract
//!
//! - `Const`: `createProxyIdentifier`; the mechanism id this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `createProxyIdentifier('MainThreadX')` declaration.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Proxies`
/// collector).
pub const Const: &str = "createProxyIdentifier";
