//! # Store::Foundation::Vocabulary::Collector::Commands: the command-registration collector (`Fact::Declaration::Commands`)
//!
//! ## Contract
//!
//! - `Const`: `Commands`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The command-registration collector (`Fact::Declaration::Commands`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Commands";
