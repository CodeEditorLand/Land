//! # Store::Foundation::Vocabulary::Collector::Proxies: the proxy-identifier collector (`Fact::Declaration::Proxies`)
//!
//! ## Contract
//!
//! - `Const`: `Proxies`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The proxy-identifier collector (`Fact::Declaration::Proxies`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Proxies";
