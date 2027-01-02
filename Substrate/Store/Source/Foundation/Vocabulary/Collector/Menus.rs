//! # Store::Foundation::Vocabulary::Collector::Menus: the menu-item collector (`Fact::Member::Menus`)
//!
//! ## Contract
//!
//! - `Const`: `Menus`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The menu-item collector (`Fact::Member::Menus`).
///
/// Used by: Store (`Mechanism`), Rest.
pub const Const: &str = "Menus";
