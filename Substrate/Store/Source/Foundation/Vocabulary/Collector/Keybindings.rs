//! # Store::Foundation::Vocabulary::Collector::Keybindings: the keybinding-rule collector (`Fact::Scan::Collect`)
//!
//! ## Contract
//!
//! - `Const`: `Keybindings`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The keybinding-rule collector (`Fact::Scan::Collect`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Keybindings";
