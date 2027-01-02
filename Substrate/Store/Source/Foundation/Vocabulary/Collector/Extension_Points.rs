//! # Store::Foundation::Vocabulary::Collector::Extension_Points: the extension-point collector (`Fact::Scan::Collect`)
//!
//! ## Contract
//!
//! - `Const`: `ExtensionPoints`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The extension-point collector (`Fact::Scan::Collect`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "ExtensionPoints";
