//! # Store::Foundation::Vocabulary::Collector: the collector names the mechanism rows point at
//!
//! Used by: Store (`Mechanism` rows), Rest (the `Fact` collectors name the
//! mechanism they feed).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Collector` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value.
//!   Leaves: `Pending`, `Channels`, `Proxies`, `Commands`, `Keybindings`,
//!   `Menus`, `Extension_Points`, `Services`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Pending;
pub mod Channels;
pub mod Proxies;
pub mod Commands;
pub mod Keybindings;
pub mod Menus;
pub mod Extension_Points;
pub mod Services;
