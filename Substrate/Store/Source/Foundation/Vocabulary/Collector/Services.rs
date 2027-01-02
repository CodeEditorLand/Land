//! # Store::Foundation::Vocabulary::Collector::Services: the service-decorator collector (`Fact::Declaration::Services`)
//!
//! ## Contract
//!
//! - `Const`: `Services`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The service-decorator collector (`Fact::Declaration::Services`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Services";
